//! 本地 OpenAI 兼容 HTTP 网关（仅监听 127.0.0.1）。
//!
//! 暴露 `/health`、`/v1/models` 和 `/v1/chat/completions`，底层直接复用
//! Muse 原生轻量协议（Noise_XX + Protobuf）与按剩余额度排序/撞限额自动换号逻辑，
//! 方便接入 Antigravity / VS Code / Cursor / 本地自动化脚本。

use crate::browser_bridge::{constant_time_eq, generate_bridge_token};
use crate::protocol_client::ProtocolOutcome;
use crate::session_manager::SessionManager;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::AppHandle;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

pub const DEFAULT_OPENAI_GATEWAY_PORT: u16 = 17880;
const MAX_HTTP_HEADER_BYTES: usize = 32 * 1024;
const MAX_HTTP_BODY_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenAiGatewayConfig {
  #[serde(default)]
  pub enabled: bool,
  #[serde(default = "default_openai_gateway_port")]
  pub port: u16,
  #[serde(default)]
  pub api_key: String,
}

pub fn default_openai_gateway_port() -> u16 {
  DEFAULT_OPENAI_GATEWAY_PORT
}

impl Default for OpenAiGatewayConfig {
  fn default() -> Self {
    Self {
      enabled: false,
      port: default_openai_gateway_port(),
      api_key: String::new(),
    }
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenAiGatewayStatus {
  pub running: bool,
  pub port: u16,
  pub base_url: String,
  pub api_key: String,
  pub last_error: Option<String>,
  pub muse_accounts: usize,
}

pub struct OpenAiGatewayRuntime {
  running: Arc<AtomicBool>,
  active_port: Arc<StdMutex<u16>>,
  last_error: Arc<StdMutex<Option<String>>>,
  config: Arc<StdMutex<OpenAiGatewayConfig>>,
  shutdown_tx: StdMutex<Option<oneshot::Sender<()>>>,
}

impl OpenAiGatewayRuntime {
  pub fn new(mut initial: OpenAiGatewayConfig) -> Self {
    if initial.port == 0 {
      initial.port = default_openai_gateway_port();
    }
    if initial.api_key.trim().is_empty() {
      initial.api_key = format!("sk-diehao-{}", generate_bridge_token());
    }
    Self {
      running: Arc::new(AtomicBool::new(false)),
      active_port: Arc::new(StdMutex::new(initial.port)),
      last_error: Arc::new(StdMutex::new(None)),
      config: Arc::new(StdMutex::new(initial)),
      shutdown_tx: StdMutex::new(None),
    }
  }

  pub fn status(&self, muse_accounts: usize) -> OpenAiGatewayStatus {
    let cfg = self.config.lock().map(|g| g.clone()).unwrap_or_default();
    let port = self.active_port.lock().map(|g| *g).unwrap_or(cfg.port);
    let last_error = self.last_error.lock().ok().and_then(|g| g.clone());
    OpenAiGatewayStatus {
      running: self.running.load(Ordering::SeqCst),
      port,
      base_url: format!("http://127.0.0.1:{port}/v1"),
      api_key: cfg.api_key,
      last_error,
      muse_accounts,
    }
  }

  pub fn stop(&self) {
    if let Ok(mut guard) = self.shutdown_tx.lock() {
      if let Some(tx) = guard.take() {
        let _ = tx.send(());
      }
    }
    self.running.store(false, Ordering::SeqCst);
  }

  pub async fn apply_config(
    &self,
    app: AppHandle,
    mgr: Arc<SessionManager>,
    mut next: OpenAiGatewayConfig,
  ) -> Result<(), String> {
    if next.port == 0 {
      next.port = default_openai_gateway_port();
    }
    if next.api_key.trim().is_empty() {
      next.api_key = format!("sk-diehao-{}", generate_bridge_token());
    }
    if let Ok(mut guard) = self.config.lock() {
      *guard = next.clone();
    }
    self.stop();
    if !next.enabled {
      if let Ok(mut err) = self.last_error.lock() {
        *err = None;
      }
      return Ok(());
    }

    let addr = format!("127.0.0.1:{}", next.port);
    let listener = match TcpListener::bind(&addr).await {
      Ok(l) => l,
      Err(e) => {
        let msg = format!("无法监听 {addr}：{e}");
        if let Ok(mut err) = self.last_error.lock() {
          *err = Some(msg.clone());
        }
        return Err(msg);
      }
    };
    let bound_port = listener.local_addr().map(|a| a.port()).unwrap_or(next.port);
    if let Ok(mut p) = self.active_port.lock() {
      *p = bound_port;
    }
    if let Ok(mut err) = self.last_error.lock() {
      *err = None;
    }
    self.running.store(true, Ordering::SeqCst);

    let (tx, mut rx) = oneshot::channel::<()>();
    if let Ok(mut guard) = self.shutdown_tx.lock() {
      *guard = Some(tx);
    }

    let running_flag = self.running.clone();
    let cfg_ref = self.config.clone();
    tokio::spawn(async move {
      loop {
        tokio::select! {
          _ = &mut rx => break,
          accepted = listener.accept() => {
            let Ok((stream, _)) = accepted else { continue; };
            let app_c = app.clone();
            let mgr_c = mgr.clone();
            let cfg_c = cfg_ref.clone();
            tokio::spawn(async move {
              let _ = handle_connection(stream, app_c, mgr_c, cfg_c).await;
            });
          }
        }
      }
      running_flag.store(false, Ordering::SeqCst);
    });
    Ok(())
  }
}

fn unix_secs() -> u64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map(|d| d.as_secs())
    .unwrap_or(0)
}

fn is_quota_or_limit_msg(msg: &str) -> bool {
  let low = msg.to_ascii_lowercase();
  low.contains("quota")
    || low.contains("rate limit")
    || low.contains("rate_limit")
    || low.contains("too many requests")
    || low.contains("429")
    || msg.contains("限额")
    || msg.contains("额度")
    || msg.contains("已达上限")
}

fn flatten_messages_to_prompt(messages: &[Value]) -> String {
  let mut parts: Vec<String> = Vec::new();
  for msg in messages {
    let role = msg.get("role").and_then(|v| v.as_str()).unwrap_or("user");
    let content = match msg.get("content") {
      Some(Value::String(s)) => s.trim().to_string(),
      Some(Value::Array(items)) => items
        .iter()
        .filter_map(|item| {
          if item.get("type").and_then(|t| t.as_str()) == Some("text") {
            item.get("text").and_then(|t| t.as_str()).map(str::to_string)
          } else {
            None
          }
        })
        .collect::<Vec<_>>()
        .join("\n"),
      _ => String::new(),
    };
    if content.is_empty() {
      continue;
    }
    match role {
      "system" => parts.push(format!("[System]\n{content}")),
      "assistant" => parts.push(format!("[Assistant]\n{content}")),
      _ => {
        if messages.len() == 1 {
          parts.push(content);
        } else {
          parts.push(format!("[User]\n{content}"));
        }
      }
    }
  }
  parts.join("\n\n")
}

async fn write_http_response(
  stream: &mut TcpStream,
  status: u16,
  reason: &str,
  content_type: &str,
  body: &str,
) -> Result<(), std::io::Error> {
  let head = format!(
    "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: http://127.0.0.1\r\nAccess-Control-Allow-Headers: Authorization, Content-Type\r\nConnection: close\r\n\r\n",
    body.len()
  );
  stream.write_all(head.as_bytes()).await?;
  stream.write_all(body.as_bytes()).await?;
  stream.flush().await
}

async fn read_http_request(stream: &mut TcpStream) -> Result<(String, String, Vec<(String, String)>, Vec<u8>), String> {
  let mut buf = Vec::with_capacity(4096);
  let mut tmp = [0u8; 4096];
  let header_end = loop {
    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
      break pos;
    }
    if buf.len() > MAX_HTTP_HEADER_BYTES {
      return Err("HTTP header too large".to_string());
    }
    let n = tokio::time::timeout(Duration::from_secs(10), stream.read(&mut tmp))
      .await
      .map_err(|_| "Read timeout".to_string())?
      .map_err(|e| e.to_string())?;
    if n == 0 {
      return Err("Connection closed".to_string());
    }
    buf.extend_from_slice(&tmp[..n]);
  };

  let head_str = String::from_utf8_lossy(&buf[..header_end]).to_string();
  let mut lines = head_str.lines();
  let req_line = lines.next().ok_or_else(|| "Empty request line".to_string())?;
  let mut req_parts = req_line.split_whitespace();
  let method = req_parts.next().unwrap_or("").to_ascii_uppercase();
  let raw_path = req_parts.next().unwrap_or("/");
  let path = raw_path.split('?').next().unwrap_or("/").to_string();

  let mut headers = Vec::new();
  let mut content_length: usize = 0;
  for line in lines {
    if let Some((k, v)) = line.split_once(':') {
      let key = k.trim().to_ascii_lowercase();
      let val = v.trim().to_string();
      if key == "content-length" {
        content_length = val.parse::<usize>().unwrap_or(0);
      }
      headers.push((key, val));
    }
  }
  if content_length > MAX_HTTP_BODY_BYTES {
    return Err("Request body too large".to_string());
  }

  let mut body = buf[header_end + 4..].to_vec();
  while body.len() < content_length {
    let n = tokio::time::timeout(Duration::from_secs(15), stream.read(&mut tmp))
      .await
      .map_err(|_| "Body read timeout".to_string())?
      .map_err(|e| e.to_string())?;
    if n == 0 {
      break;
    }
    body.extend_from_slice(&tmp[..n]);
  }
  body.truncate(content_length);
  Ok((method, path, headers, body))
}

async fn handle_connection(
  mut stream: TcpStream,
  app: AppHandle,
  mgr: Arc<SessionManager>,
  cfg_ref: Arc<StdMutex<OpenAiGatewayConfig>>,
) -> Result<(), String> {
  let (method, path, headers, body) = match read_http_request(&mut stream).await {
    Ok(req) => req,
    Err(e) => {
      let _ = write_http_response(
        &mut stream,
        400,
        "Bad Request",
        "application/json",
        &json!({ "error": { "message": e } }).to_string(),
      )
      .await;
      return Err(e);
    }
  };

  if method == "OPTIONS" {
    let _ = write_http_response(&mut stream, 204, "No Content", "text/plain", "").await;
    return Ok(());
  }

  if method == "GET" && path == "/health" {
    let count = mgr.count_muse_accounts().await;
    let payload = json!({
      "ok": true,
      "service": "diehao-muse-gateway",
      "museAccounts": count,
    });
    let _ = write_http_response(&mut stream, 200, "OK", "application/json", &payload.to_string()).await;
    return Ok(());
  }

  let expected_key = cfg_ref
    .lock()
    .map(|g| g.api_key.clone())
    .unwrap_or_default();
  let auth_header = headers
    .iter()
    .find(|(k, _)| k == "authorization")
    .map(|(_, v)| v.as_str())
    .unwrap_or("");
  let provided = auth_header
    .strip_prefix("Bearer ")
    .or_else(|| auth_header.strip_prefix("bearer "))
    .map(str::trim)
    .unwrap_or("");
  if expected_key.is_empty() || !constant_time_eq(provided, &expected_key) {
    let _ = write_http_response(
      &mut stream,
      401,
      "Unauthorized",
      "application/json",
      &json!({ "error": { "message": "Invalid API key", "type": "auth_error" } }).to_string(),
    )
    .await;
    return Ok(());
  }

  if method == "GET" && path == "/v1/models" {
    let now = unix_secs();
    let payload = json!({
      "object": "list",
      "data": [
        { "id": "muse", "object": "model", "created": now, "owned_by": "diehao" },
        { "id": "muse-auto", "object": "model", "created": now, "owned_by": "diehao" }
      ]
    });
    let _ = write_http_response(&mut stream, 200, "OK", "application/json", &payload.to_string()).await;
    return Ok(());
  }

  if method == "POST" && path == "/v1/chat/completions" {
    let req_json: Value = match serde_json::from_slice(&body) {
      Ok(v) => v,
      Err(e) => {
        let _ = write_http_response(
          &mut stream,
          400,
          "Bad Request",
          "application/json",
          &json!({ "error": { "message": format!("Invalid JSON: {e}") } }).to_string(),
        )
        .await;
        return Ok(());
      }
    };
    let model = req_json
      .get("model")
      .and_then(|v| v.as_str())
      .unwrap_or("muse")
      .to_string();
    let stream_mode = req_json
      .get("stream")
      .and_then(|v| v.as_bool())
      .unwrap_or(false);
    let messages = req_json
      .get("messages")
      .and_then(|v| v.as_array())
      .cloned()
      .unwrap_or_default();
    let prompt = flatten_messages_to_prompt(&messages);
    if prompt.trim().is_empty() {
      let _ = write_http_response(
        &mut stream,
        400,
        "Bad Request",
        "application/json",
        &json!({ "error": { "message": "messages cannot be empty" } }).to_string(),
      )
      .await;
      return Ok(());
    }

    let candidates = mgr.list_ranked_muse_gateway_candidates().await;
    if candidates.is_empty() {
      let _ = write_http_response(
        &mut stream,
        503,
        "Service Unavailable",
        "application/json",
        &json!({ "error": { "message": "No available Muse accounts in Diehao" } }).to_string(),
      )
      .await;
      return Ok(());
    }

    let mut last_err = String::from("All Muse accounts failed");
    let mut final_reply: Option<String> = None;
    for (key, alias, proxy_url) in candidates.into_iter().take(3) {
      let cookie_header = match mgr.read_gateway_muse_cookie(&app, &key).await {
        Ok(c) if !c.trim().is_empty() => c,
        Ok(_) => {
          last_err = format!("账号「{alias}」缺少有效 Cookie");
          continue;
        }
        Err(e) => {
          last_err = format!("账号「{alias}」读取 Cookie 失败：{e}");
          continue;
        }
      };
      match crate::protocol_muse::send_and_stream_reply(
        proxy_url.as_ref(),
        &cookie_header,
        &prompt,
        &[],
        None,
      )
      .await
      {
        ProtocolOutcome::Ok(reply) => {
          final_reply = Some(reply.text);
          break;
        }
        ProtocolOutcome::NeedsAuth(msg) => {
          last_err = format!("账号「{alias}」登录态失效：{msg}");
          continue;
        }
        ProtocolOutcome::FallbackWebView(msg) => {
          last_err = format!("账号「{alias}」协议错误：{msg}");
          if is_quota_or_limit_msg(&msg) {
            continue;
          }
          continue;
        }
        ProtocolOutcome::NeedsApproval { .. } => {
          last_err = format!("账号「{alias}」需要人工审批权限");
          continue;
        }
      }
    }

    let Some(content) = final_reply else {
      let _ = write_http_response(
        &mut stream,
        502,
        "Bad Gateway",
        "application/json",
        &json!({ "error": { "message": last_err, "type": "upstream_error" } }).to_string(),
      )
      .await;
      return Ok(());
    };

    let completion_id = format!("chatcmpl-{}", uuid::Uuid::new_v4().simple());
    let created = unix_secs();
    if stream_mode {
      let chunk = json!({
        "id": completion_id,
        "object": "chat.completion.chunk",
        "created": created,
        "model": model,
        "choices": [{
          "index": 0,
          "delta": { "role": "assistant", "content": content },
          "finish_reason": "stop"
        }]
      });
      let body = format!("data: {chunk}\n\ndata: [DONE]\n\n");
      let _ = write_http_response(&mut stream, 200, "OK", "text/event-stream; charset=utf-8", &body).await;
    } else {
      let payload = json!({
        "id": completion_id,
        "object": "chat.completion",
        "created": created,
        "model": model,
        "choices": [{
          "index": 0,
          "message": { "role": "assistant", "content": content },
          "finish_reason": "stop"
        }],
        "usage": {
          "prompt_tokens": 0,
          "completion_tokens": 0,
          "total_tokens": 0
        }
      });
      let _ = write_http_response(&mut stream, 200, "OK", "application/json", &payload.to_string()).await;
    }
    return Ok(());
  }

  let _ = write_http_response(
    &mut stream,
    404,
    "Not Found",
    "application/json",
    &json!({ "error": { "message": "Not found" } }).to_string(),
  )
  .await;
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn flatten_single_and_multi_turn_messages() {
    let single = vec![json!({ "role": "user", "content": "Hello Muse" })];
    assert_eq!(flatten_messages_to_prompt(&single), "Hello Muse");

    let multi = vec![
      json!({ "role": "system", "content": "Be concise" }),
      json!({ "role": "user", "content": "Hi" }),
    ];
    assert_eq!(
      flatten_messages_to_prompt(&multi),
      "[System]\nBe concise\n\n[User]\nHi"
    );
  }

  #[test]
  fn quota_error_detection_matches_common_signals() {
    assert!(is_quota_or_limit_msg("HTTP 429 Too Many Requests"));
    assert!(is_quota_or_limit_msg("今日额度已用完"));
    assert!(is_quota_or_limit_msg("rate_limit exceeded"));
    assert!(!is_quota_or_limit_msg("network timeout"));
  }
}

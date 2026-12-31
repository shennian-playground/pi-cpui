//! HTTP through ureq, replacing the per-call-site curl spawns.

/// General httpProxy setting (settings.json) applied to our ureq agent;
/// matches what the settings toggle persists for pi itself.
fn configured_proxy() -> Option<ureq::Proxy> {
    let path = format!("{}/settings.json", crate::agent_dir());
    let text = std::fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let addr = v.get("httpProxy")?.as_str()?.trim();
    if addr.is_empty() { return None; }
    ureq::Proxy::new(addr).ok()
}

fn agent(secs: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(secs)))
        .http_status_as_error(false)
        .proxy(configured_proxy())
        .build()
        .into()
}

pub fn get_text(url: &str, secs: u64) -> Option<String> {
    let mut resp = agent(secs).get(url).call().ok()?;
    resp.body_mut().read_to_string().ok()
}

pub fn get_bytes(url: &str, secs: u64) -> Option<Vec<u8>> {
    let mut resp = agent(secs).get(url).call().ok()?;
    resp.body_mut().read_to_vec().ok()
}

/// Status code of a GET with a bearer key (provider test).
pub fn get_status_bearer(url: &str, key: &str, secs: u64) -> Result<u16, String> {
    let resp = agent(secs)
        .get(url)
        .header("Authorization", format!("Bearer {key}"))
        .call()
        .map_err(|e| e.to_string())?;
    Ok(resp.status().as_u16())
}

pub fn post_json(url: &str, body: &str, secs: u64) -> Result<String, String> {
    let mut resp = agent(secs)
        .post(url)
        .header("Content-Type", "application/json")
        .send(body)
        .map_err(|e| e.to_string())?;
    resp.body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())
}

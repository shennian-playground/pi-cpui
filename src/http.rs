//! HTTP through ureq, replacing the per-call-site curl spawns.

fn agent(secs: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(secs)))
        .http_status_as_error(false)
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

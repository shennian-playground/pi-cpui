//! Settings persistence/write-back, split from settings_pages.rs
//! (Winc settings layout split pattern: pages vs controls vs save).

use crate::components::settings_pages::CfgState;

/// Read a JSONC config file as serde_json::Value (comments/trailing commas ok).
fn read_jsonc_value(path: &str) -> Result<serde_json::Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    // Direct parse first: jsonc-to-json mangles some pretty JSON whose
    // strings contain // (observed: dropped comma after nested object).
    if let Ok(v) = serde_json::from_str(&text) { return Ok(v); }
    let json = jsonc_to_json::jsonc_to_json(&text);
    serde_json::from_str(&json).map_err(|e| e.to_string())
}

fn write_json_value(path: &str, v: &serde_json::Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    std::fs::write(path, text + "\n").map_err(|e| e.to_string())
}

/// Save selected provider fields back to models.json.
/// Preserves all other fields/models; masked apiKey is left untouched.
pub fn save_models(cfg: &CfgState) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let mut v = match read_jsonc_value(&path) {
        Ok(v) => v,
        Err(e) => return format!("保存失败：{e}"),
    };
    let Some(providers) = v.get_mut("providers").and_then(|p| p.as_object_mut()) else {
        return "保存失败：models.json 无 providers".to_string();
    };
    let sel = cfg.selected.get("provider").copied().unwrap_or(0);
    let old_name = providers.keys().nth(sel).cloned().unwrap_or_default();
    let Some((_name, prov)) = providers.iter_mut().nth(sel) else {
        return "保存失败：无 provider".to_string();
    };
    let Some(obj) = prov.as_object_mut() else {
        return "保存失败：provider 不是对象".to_string();
    };
    if let Some(api) = cfg.texts.get(&format!("model:provider:{old_name}:API")) {
        if !api.is_empty() { obj.insert("api".into(), serde_json::Value::String(api.clone())); }
    }
    if let Some(disp) = cfg.texts.get(&format!("model:provider:{old_name}:显示名称")) {
        if !disp.is_empty() && *disp != old_name {
            obj.insert("name".into(), serde_json::Value::String(disp.clone()));
        }
    }
    if let Some(base) = cfg.texts.get(&format!("model:provider:{old_name}:Base URL")) {
        if !base.is_empty() { obj.insert("baseUrl".into(), serde_json::Value::String(base.clone())); }
    }
    if let Some(key) = cfg.texts.get(&format!("model:provider:{old_name}:API Key")) {
        if !key.is_empty() && !key.chars().all(|c| c == '•') {
            obj.insert("apiKey".into(), serde_json::Value::String(key.clone()));
        }
    }
    let nheaders = cfg.values.get("model:headers").copied().unwrap_or(0.0) as usize;
    if nheaders > 0 {
        let mut headers = serde_json::Map::new();
        for hi in 0..nheaders {
            let k = cfg.texts.get(&format!("model:header:{hi}:key")).cloned().unwrap_or_default();
            let val = cfg.texts.get(&format!("model:header:{hi}:value")).cloned().unwrap_or_default();
            if !k.is_empty() { headers.insert(k, serde_json::Value::String(val)); }
        }
        obj.insert("headers".into(), serde_json::Value::Object(headers));
    }
    // Provider ID rename: move first provider under new key.
    if let Some(new_id) = cfg.texts.get(&format!("model:provider:{old_name}:Provider ID")) {
        if !new_id.is_empty() && *new_id != old_name {
            if let Some(providers) = v.get_mut("providers").and_then(|p| p.as_object_mut()) {
                if let Some(prov) = providers.remove(&old_name) {
                    providers.insert(new_id.clone(), prov);
                }
            }
        }
    }
    crate::file_cache::invalidate(&path);
    match write_json_value(&path, &v) {
        Ok(()) => "已保存到 models.json".to_string(),
        Err(e) => format!("保存失败：{e}"),
    }
}

/// Add a new provider (provider-N, first free N) to models.json,
/// select it, return notice. Empty baseUrl/apiKey/api defaults.
pub fn add_provider(cfg: &mut CfgState) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let mut v = match read_jsonc_value(&path) {
        Ok(v) => v,
        Err(_) => serde_json::json!({"providers": {}}),
    };
    if v.get("providers").and_then(|p| p.as_object()).is_none() {
        v["providers"] = serde_json::json!({});
    }
    let providers = v["providers"].as_object_mut().unwrap();
    let mut n = 1;
    while providers.contains_key(&format!("provider-{n}")) { n += 1; }
    let name = format!("provider-{n}");
    providers.insert(name.clone(), serde_json::json!({
        "baseUrl": "", "apiKey": "", "api": "openai-completions", "models": []
    }));
    let idx = providers.keys().position(|k| k == &name).unwrap_or(0);
    crate::file_cache::invalidate(&path);
    match write_json_value(&path, &v) {
        Ok(()) => { cfg.selected.insert("provider", idx); format!("已添加 Provider {name}") }
        Err(e) => format!("添加失败：{e}"),
    }
}

/// Delete selected provider from models.json; selected clamps to
/// the neighbouring valid index. Last provider is kept (web note:
/// at least one enabled model must remain).
pub fn delete_provider(cfg: &mut CfgState) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let mut v = match read_jsonc_value(&path) {
        Ok(v) => v, Err(e) => return format!("删除失败：{e}"),
    };
    let Some(providers) = v.get_mut("providers").and_then(|p| p.as_object_mut()) else {
        return "删除失败：无 providers".to_string();
    };
    if providers.len() <= 1 { return "至少需要保留一个 Provider".to_string(); }
    let sel = cfg.selected.get("provider").copied().unwrap_or(0).min(providers.len() - 1);
    let name = providers.keys().nth(sel).cloned().unwrap_or_default();
    providers.remove(&name);
    let new_sel = sel.min(providers.len() - 1);
    crate::file_cache::invalidate(&path);
    match write_json_value(&path, &v) {
        Ok(()) => { cfg.selected.insert("provider", new_sel); format!("已删除 Provider {name}") }
        Err(e) => format!("删除失败：{e}"),
    }
}

/// Save MCP server url/enabled back to mcp.json; preserves other fields.
pub fn save_mcp(cfg: &CfgState) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/mcp.json");
    let mut v = match read_jsonc_value(&path) {
        Ok(v) => v,
        Err(e) => return format!("保存失败：{e}"),
    };
    let Some(servers) = v.get_mut("mcpServers").and_then(|p| p.as_object_mut()) else {
        return "保存失败：mcp.json 无 mcpServers".to_string();
    };
    for (name, srv) in servers.iter_mut() {
        let Some(obj) = srv.as_object_mut() else { continue };
        if let Some(url) = cfg.texts.get(&format!("mcp:{name}:url")) {
            if !url.is_empty() { obj.insert("url".into(), serde_json::Value::String(url.clone())); }
        }
        if let Some(on) = cfg.toggles.get(&format!("mcp:{name}:enabled")) {
            obj.insert("enabled".into(), serde_json::Value::Bool(*on));
        }
        if let Some(exp) = cfg.choices.iter().find(|(k, _)| **k == format!("mcp:{name}:exposure")).map(|(_, v)| v) {
            obj.insert("exposure".into(), serde_json::Value::String(
                if *exp == 1 { "direct".into() } else { "codemode".into() }));
        }
    }
    match write_json_value(&path, &v) {
        Ok(()) => "已保存到 mcp.json".to_string(),
        Err(e) => format!("保存失败：{e}"),
    }
}

/// Remove one MCP server from mcp.json.

pub fn add_mcp(cfg: &mut CfgState) -> String {
    let path = format!("{}/mcp.json", crate::agent_dir());
    let mut v = read_jsonc_value(&path).unwrap_or_else(|_| serde_json::json!({"mcpServers": {}}));
    let servers = v.get_mut("mcpServers").and_then(|x| x.as_object_mut());
    let Some(servers) = servers else { return "添加失败：mcp.json 无 mcpServers".to_string(); };
    let mut n = 1;
    let name = loop {
        let cand = format!("mcp-{n}");
        if !servers.contains_key(&cand) { break cand; }
        n += 1;
    };
    servers.insert(name.clone(), serde_json::json!({"url": "", "enabled": true}));
    let idx = servers.keys().position(|k| k == &name).unwrap_or(0);
    match write_json_value(&path, &v) {
        Ok(_) => { cfg.selected.insert("MCP", idx + 1); crate::file_cache::invalidate(&path); format!("已添加 MCP {name}") }
        Err(e) => format!("添加失败：{e}"),
    }
}

/// Removed MCP entry held for undo (McpConfig.tsx: 60 seconds to undo).
pub static MCP_UNDO: std::sync::Mutex<Option<(String, serde_json::Value, std::time::Instant)>> =
    std::sync::Mutex::new(None);
pub const MCP_UNDO_WINDOW_MS: u64 = 60_000;

pub fn remove_mcp(name: &str) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/mcp.json");
    let mut v = match read_jsonc_value(&path) {
        Ok(v) => v,
        Err(e) => return format!("移除失败：{e}"),
    };
    let Some(servers) = v.get_mut("mcpServers").and_then(|p| p.as_object_mut()) else {
        return "移除失败：mcp.json 无 mcpServers".to_string();
    };
    let Some(entry) = servers.remove(name) else {
        return format!("移除失败：无 {name}");
    };
    match write_json_value(&path, &v) {
        Ok(()) => {
            *MCP_UNDO.lock().unwrap() =
                Some((name.to_string(), entry, std::time::Instant::now()));
            format!("已移除 {name}（60 秒内可撤销）")
        }
        Err(e) => format!("移除失败：{e}"),
    }
}

/// Undo the last MCP removal inside the 60 s window.
pub fn undo_remove_mcp() -> String {
    let Some((name, entry, at)) = MCP_UNDO.lock().unwrap().take() else {
        return "无可撤销的移除".to_string();
    };
    if at.elapsed().as_millis() > MCP_UNDO_WINDOW_MS as u128 {
        return "撤销窗口已过（60 秒）".to_string();
    }
    let agent = crate::agent_dir();
    let path = format!("{agent}/mcp.json");
    let mut v = match read_jsonc_value(&path) {
        Ok(v) => v,
        Err(e) => return format!("撤销失败：{e}"),
    };
    let Some(servers) = v.get_mut("mcpServers").and_then(|p| p.as_object_mut()) else {
        return "撤销失败：mcp.json 无 mcpServers".to_string();
    };
    servers.insert(name.clone(), entry);
    match write_json_value(&path, &v) {
        Ok(()) => format!("已恢复 {name}"),
        Err(e) => format!("撤销失败：{e}"),
    }
}


/// Fetch model ids into cfg for the import checklist.
pub fn fetch_models_into(cfg: &mut CfgState, base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    if base.is_empty() { return "导入失败：Base URL 为空".to_string(); }
    let url = format!("{base}/models");
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(8)))
        .build().into();
    match agent.get(&url).call() {
        Ok(mut resp) => match resp.body_mut().read_to_string() {
            Ok(text) => {
                let ids: Vec<String> = serde_json::from_str::<serde_json::Value>(&text).ok()
                    .and_then(|v| v.get("data").and_then(|d| d.as_array()).cloned())
                    .unwrap_or_default().iter()
                    .filter_map(|m| m.get("id").and_then(|i| i.as_str()).map(|s| s.to_string()))
                    .collect();
                if ids.is_empty() { return format!("导入失败：响应无模型（{url}）"); }
                let n = ids.len();
                cfg.texts.insert("model:import:list".into(), ids.join("\n"));
                format!("已获取 {n} 个模型")
            }
            Err(e) => format!("导入失败：{e}"),
        },
        Err(e) => format!("导入失败：{e}"),
    }
}

/// Existing model ids of first provider (for 已添加 marking).
pub fn existing_model_ids(cfg: &CfgState) -> Vec<String> {
    let sel = cfg.selected.get("provider").copied().unwrap_or(0);
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let Ok(v) = read_jsonc_value(&path) else { return Vec::new() };
    let Some(providers) = v.get("providers").and_then(|p| p.as_object()) else { return Vec::new() };
    let Some((_n, prov)) = providers.iter().nth(sel) else { return Vec::new() };
    prov.get("models").and_then(|m| m.as_array()).map(|a| a.iter()
        .filter_map(|m| m.get("id").and_then(|i| i.as_str()).map(|s| s.to_string())).collect())
        .unwrap_or_default()
}

/// Append checked import models to first provider's models array.
pub fn add_selected_models(cfg: &CfgState) -> String {
    let sel = cfg.selected.get("provider").copied().unwrap_or(0);
    let list = cfg.texts.get("model:import:list").cloned().unwrap_or_default();
    let picked: Vec<String> = list.lines()
        .filter(|id| cfg.toggles.get(&format!("import:{id}")).copied().unwrap_or(false))
        .map(|s| s.to_string()).collect();
    if picked.is_empty() { return "未选择模型".to_string(); }
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let mut v = match read_jsonc_value(&path) { Ok(v) => v, Err(e) => return format!("添加失败：{e}") };
    let Some(providers) = v.get_mut("providers").and_then(|p| p.as_object_mut()) else {
        return "添加失败：无 providers".to_string();
    };
    let Some((_n, prov)) = providers.iter_mut().nth(sel) else { return "添加失败：无 provider".to_string() };
    let Some(obj) = prov.as_object_mut() else { return "添加失败：provider 不是对象".to_string() };
    let models = obj.entry("models".to_string())
        .or_insert_with(|| serde_json::Value::Array(Vec::new()));
    let Some(arr) = models.as_array_mut() else { return "添加失败：models 不是数组".to_string() };
    let existing: Vec<String> = arr.iter()
        .filter_map(|m| m.get("id").and_then(|i| i.as_str()).map(|s| s.to_string())).collect();
    let mut added = 0;
    for id in &picked {
        if !existing.contains(id) {
            arr.push(serde_json::json!({"id": id}));
            added += 1;
        }
    }
    match write_json_value(&path, &v) {
        Ok(()) => format!("已添加 {added} 个模型"),
        Err(e) => format!("添加失败：{e}"),
    }
}

#[cfg(test)]
mod save_tests {
    use super::*;
    #[test]
    fn save_models_and_mcp_isolated() {
        let dir = std::env::temp_dir().join("pi-cpui-save-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("models.json"),
            r#"{"providers":{"iso":{"baseUrl":"http://old/v1","apiKey":"keep-me","api":"openai-completions","models":[{"id":"m1"}]},"zeta":{"baseUrl":"http://z/v1","apiKey":"zkey","models":[{"id":"z1"}]}}}"#).unwrap();
        std::fs::write(dir.join("mcp.json"),
            r#"{"mcpServers":{"iso-mcp":{"url":"http://old/mcp","enabled":true},"gone":{"url":"http://x"}}}"#).unwrap();
        std::env::set_var("PI_CPUI_AGENT_DIR", &dir);
        let mut cfg = CfgState::default();
        cfg.texts.insert("model:provider:iso:Base URL".into(), "http://new/v1".into());
        cfg.texts.insert("model:provider:iso:API Key".into(), "••••••".into());
        cfg.values.insert("model:headers", 1.0);
        cfg.texts.insert("model:header:0:key".into(), "X-Test".into());
        cfg.texts.insert("model:header:0:value".into(), "1".into());
        assert_eq!(save_models(&cfg), "已保存到 models.json");
        let v = read_jsonc_value(dir.join("models.json").to_str().unwrap()).unwrap();
        let p = &v["providers"]["iso"];
        assert_eq!(p["baseUrl"], "http://new/v1");
        assert_eq!(p["apiKey"], "keep-me");
        assert_eq!(p["headers"]["X-Test"], "1");
        assert_eq!(p["models"][0]["id"], "m1");
        cfg.texts.insert("mcp:iso-mcp:url".into(), "http://new/mcp".into());
        cfg.toggles.insert("mcp:iso-mcp:enabled".into(), false);
        assert_eq!(save_mcp(&cfg), "已保存到 mcp.json");
        assert_eq!(remove_mcp("gone"), "已移除 gone（60 秒内可撤销）");
        let v = read_jsonc_value(dir.join("mcp.json").to_str().unwrap()).unwrap();
        assert_eq!(v["mcpServers"]["iso-mcp"]["url"], "http://new/mcp");
        assert_eq!(v["mcpServers"]["iso-mcp"]["enabled"], false);
        assert!(v["mcpServers"].get("gone").is_none());
        cfg.texts.insert("model:import:list".into(), "m1\nm2".into());
        cfg.toggles.insert("import:m1".into(), true);
        cfg.toggles.insert("import:m2".into(), true);
        assert_eq!(add_selected_models(&cfg), "已添加 1 个模型");
        assert_eq!(existing_model_ids(&cfg), vec!["m1".to_string(), "m2".to_string()]);
        // Second provider: select index 1, edit only zeta.
        cfg.selected.insert("provider", 1);
        cfg.texts.insert("model:provider:zeta:Base URL".into(), "http://z2/v1".into());
        cfg.texts.insert("model:provider:zeta:API Key".into(), "zkey2".into());
        assert_eq!(save_models(&cfg), "已保存到 models.json");
        let v = read_jsonc_value(dir.join("models.json").to_str().unwrap()).unwrap();
        assert_eq!(v["providers"]["zeta"]["baseUrl"], "http://z2/v1");
        assert_eq!(v["providers"]["zeta"]["apiKey"], "zkey2");
        assert_eq!(v["providers"]["iso"]["baseUrl"], "http://new/v1");
        assert_eq!(existing_model_ids(&cfg), vec!["z1".to_string()]);
        assert_eq!(add_provider(&mut cfg), "已添加 Provider provider-1");
        let v = read_jsonc_value(dir.join("models.json").to_str().unwrap()).unwrap();
        assert_eq!(v["providers"]["provider-1"]["api"], "openai-completions");
        assert_eq!(cfg.selected.get("provider"), Some(&1));
        // Delete selected (provider-1 at idx1): key gone, sel clamps.
        assert_eq!(delete_provider(&mut cfg), "已删除 Provider provider-1");
        let v = read_jsonc_value(dir.join("models.json").to_str().unwrap()).unwrap();
        assert!(v["providers"].get("provider-1").is_none());
        assert_eq!(cfg.selected.get("provider"), Some(&1));
        cfg.selected.insert("provider", 1);
        assert_eq!(delete_provider(&mut cfg), "已删除 Provider zeta");
        assert_eq!(cfg.selected.get("provider"), Some(&0));
        assert_eq!(delete_provider(&mut cfg), "至少需要保留一个 Provider");
        // Plugins: add two, toggle keys separate, delete clamps.
        assert_eq!(crate::components::settings_pages::add_plugin(&mut cfg), "已添加插件 plugin-1");
        assert_eq!(crate::components::settings_pages::add_plugin(&mut cfg), "已添加插件 plugin-2");
        cfg.toggles.insert("plugin:plugin-1:enabled".into(), false);
        assert_eq!(cfg.toggle("plugin:plugin-2:enabled", true), true);
        assert_eq!(crate::components::settings_pages::delete_plugin(&mut cfg), "已删除插件 plugin-2");
        assert_eq!(cfg.selected.get("插件"), Some(&0));
        assert!(dir.join("extensions/plugin-1.ts").exists());
        let note = add_mcp(&mut cfg);
        assert!(note.contains("mcp-1"), "{note}");
        let mcp2 = read_jsonc_value(dir.join("mcp.json").to_str().unwrap()).unwrap();
        assert!(mcp2["mcpServers"].get("mcp-1").is_some());
        assert_eq!(cfg.selected.get("MCP").copied(), Some(2));
        std::env::remove_var("PI_CPUI_AGENT_DIR");
    }
}

pub fn add_model(cfg: &mut CfgState, provider: &str) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let mut v = match read_jsonc_value(&path) { Ok(v) => v, Err(e) => return format!("添加失败：{e}") };
    let Some(models) = v.get_mut("providers").and_then(|p| p.get_mut(provider))
        .and_then(|p| p.get_mut("models")).and_then(|m| m.as_array_mut()) else {
        return "添加失败：找不到 provider".to_string();
    };
    let mut n = 1;
    while models.iter().any(|m| m.get("id").and_then(|i| i.as_str()) == Some(&format!("model-{n}"))) { n += 1; }
    let id = format!("model-{n}");
    models.push(serde_json::json!({"id": id, "reasoning": false, "input": ["text"],
        "contextWindow": 128000, "maxTokens": 16384,
        "cost": {"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0}}));
    cfg.texts.insert("model:selected".into(), format!("{provider}/{id}"));
    for k in ["ID","Name","contextWindow","maxTokens","cost:input","cost:output","cost:cacheRead","cost:cacheWrite"] {
        cfg.texts.remove(&format!("model:sel:{k}"));
    }
    cfg.values.remove("model:sel:reasoning");
    cfg.values.remove("model:sel:image");
    crate::file_cache::invalidate(&path);
    match write_json_value(&path, &v) {
        Ok(()) => format!("已添加模型 {id}"),
        Err(e) => format!("添加失败：{e}"),
    }
}

/// Save selected model fields (cfg texts model:sel:*) into models.json.
pub fn save_model(cfg: &CfgState) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let mut v = match read_jsonc_value(&path) { Ok(v) => v, Err(e) => return format!("保存失败：{e}") };
    let Some(sel) = cfg.texts.get("model:selected").cloned() else { return save_models(cfg) };
    let Some((provider, old_id)) = sel.split_once('/') else { return save_models(cfg) };
    let (provider, old_id) = (provider.to_string(), old_id.to_string());
    let Some(models) = v.get_mut("providers").and_then(|p| p.get_mut(&provider))
        .and_then(|p| p.get_mut("models")).and_then(|m| m.as_array_mut()) else {
        return "保存失败：找不到模型".to_string();
    };
    let Some(model) = models.iter_mut().find(|m| m.get("id").and_then(|i| i.as_str()) == Some(&old_id)) else {
        return "保存失败：找不到模型".to_string();
    };
    let Some(obj) = model.as_object_mut() else { return "保存失败：模型不是对象".to_string() };
    let get = |k: &str| cfg.texts.get(&format!("model:sel:{k}")).cloned().unwrap_or_default();
    let new_id = get("ID");
    if !new_id.is_empty() { obj.insert("id".into(), new_id.into()); }
    let name = get("Name");
    if name.is_empty() { obj.remove("name"); } else { obj.insert("name".into(), name.into()); }
    if cfg.toggle("model:sel:reasoning", false) { obj.insert("reasoning".into(), true.into()); }
    else { obj.remove("reasoning"); }
    let image = cfg.toggle("model:sel:image", false);
    if image { obj.insert("input".into(), serde_json::json!(["text", "image"])); }
    else { obj.remove("input"); }
    for k in ["contextWindow", "maxTokens"] {
        let v = get(k);
        if v.trim().is_empty() { obj.remove(k); }
        else if let Ok(n) = v.trim().parse::<u64>() { obj.insert(k.into(), n.into()); }
    }
    let mut cost = serde_json::Map::new();
    for k in ["input", "output", "cacheRead", "cacheWrite"] {
        let v = get(&format!("cost:{k}"));
        if let Ok(n) = v.trim().parse::<f64>() {
            cost.insert(k.into(), serde_json::json!(n));
        }
    }
    if !cost.is_empty() { obj.insert("cost".into(), serde_json::Value::Object(cost)); }
    else { obj.remove("cost"); }
    // Advanced settings (ModelsConfig.tsx): baseUrl/api/headers/imageMaxBytes
    // override the provider; empty values clear the override.
    for k in ["baseUrl", "api"] {
        let v = get(k);
        if v.trim().is_empty() { obj.remove(k); } else { obj.insert(k.into(), v.trim().to_string().into()); }
    }
    let nheaders = cfg.values.get("model:headers").copied().unwrap_or(0.0) as usize;
    let mut headers = serde_json::Map::new();
    for hi in 0..nheaders {
        let k = cfg.texts.get(&format!("model:header:{hi}:key")).cloned().unwrap_or_default();
        let val = cfg.texts.get(&format!("model:header:{hi}:value")).cloned().unwrap_or_default();
        if !k.is_empty() { headers.insert(k, val.into()); }
    }
    if !headers.is_empty() { obj.insert("headers".into(), serde_json::Value::Object(headers)); }
    else { obj.remove("headers"); }
    // inputLimits.images.resize.maxBytes (lib/model-image-limits.ts):
    // prune empty containers; invalid text is dropped rather than saved.
    let img = get("imageMaxBytes");
    let parsed = if !img.trim().is_empty() && img.trim().bytes().all(|b| b.is_ascii_digit()) {
        img.trim().parse::<u64>().ok().filter(|n| *n >= 1)
    } else { None };
    if let Some(n) = parsed {
        let lim = obj.entry("inputLimits").or_insert_with(|| serde_json::json!({}));
        if let Some(lo) = lim.as_object_mut() {
            let images = lo.entry("images").or_insert_with(|| serde_json::json!({}));
            if let Some(io) = images.as_object_mut() {
                let resize = io.entry("resize").or_insert_with(|| serde_json::json!({}));
                if let Some(ro) = resize.as_object_mut() {
                    ro.insert("maxBytes".into(), n.into());
                }
            }
        }
    } else {
        // Remove only maxBytes and prune empty containers.
        if let Some(lo) = obj.get_mut("inputLimits").and_then(|x| x.as_object_mut()) {
            if let Some(io) = lo.get_mut("images").and_then(|x| x.as_object_mut()) {
                if let Some(ro) = io.get_mut("resize").and_then(|x| x.as_object_mut()) {
                    ro.remove("maxBytes");
                }
                if io.get("resize").and_then(|x| x.as_object()).map(|o| o.is_empty()).unwrap_or(false) {
                    io.remove("resize");
                }
            }
            if lo.get("images").and_then(|x| x.as_object()).map(|o| o.is_empty()).unwrap_or(false) {
                lo.remove("images");
            }
        }
        if obj.get("inputLimits").and_then(|x| x.as_object()).map(|o| o.is_empty()).unwrap_or(false) {
            obj.remove("inputLimits");
        }
    }
    crate::file_cache::invalidate(&path);
    match write_json_value(&path, &v) {
        Ok(()) => "已保存到 models.json".to_string(),
        Err(e) => format!("保存失败：{e}"),
    }
}

pub fn delete_model(cfg: &mut CfgState) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let mut v = match read_jsonc_value(&path) { Ok(v) => v, Err(e) => return format!("删除失败：{e}") };
    let Some(sel) = cfg.texts.get("model:selected").cloned() else { return "未选择模型".to_string() };
    let Some((provider, id)) = sel.split_once('/') else { return "未选择模型".to_string() };
    let (provider, id) = (provider.to_string(), id.to_string());
    if let Some(models) = v.get_mut("providers").and_then(|p| p.get_mut(&provider))
        .and_then(|p| p.get_mut("models")).and_then(|m| m.as_array_mut()) {
        models.retain(|m| m.get("id").and_then(|i| i.as_str()) != Some(&id));
    }
    cfg.texts.remove("model:selected");
    crate::file_cache::invalidate(&path);
    match write_json_value(&path, &v) {
        Ok(()) => format!("已移除模型 {id}"),
        Err(e) => format!("删除失败：{e}"),
    }
}

/// Test: GET {baseUrl}/models with the provider key (curl, 8s cap).
pub fn test_model(cfg: &CfgState) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let Ok(v) = read_jsonc_value(&path) else { return "测试失败：读不到 models.json".to_string() };
    let Some(sel) = cfg.texts.get("model:selected").cloned() else { return "未选择模型".to_string() };
    let Some((provider, id)) = sel.split_once('/') else { return "未选择模型".to_string() };
    let prov = v.get("providers").and_then(|p| p.get(provider));
    let base = prov.and_then(|p| p.get("baseUrl")).and_then(|b| b.as_str()).unwrap_or("");
    let key = prov.and_then(|p| p.get("apiKey")).and_then(|b| b.as_str()).unwrap_or("");
    if base.is_empty() { return "测试失败：Base URL 为空".to_string() }
    let url = format!("{}/models", base.trim_end_matches('/'));
    match crate::http::get_status_bearer(&url, key, 8) {
        Ok(code) => {
            if (200..300).contains(&code) { format!("测试通过：{id}（{url} → {code}）") }
            else { format!("测试失败：{url} → {code}") }
        }
        Err(e) => format!("测试失败：{e}"),
    }
}

pub fn sort_models(provider: &str) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let mut v = match read_jsonc_value(&path) { Ok(v) => v, Err(e) => return format!("排序失败：{e}") };
    if let Some(models) = v.get_mut("providers").and_then(|p| p.get_mut(provider))
        .and_then(|p| p.get_mut("models")).and_then(|m| m.as_array_mut()) {
        models.sort_by(|a, b| {
            let ia = a.get("id").and_then(|i| i.as_str()).unwrap_or("");
            let ib = b.get("id").and_then(|i| i.as_str()).unwrap_or("");
            ia.to_lowercase().cmp(&ib.to_lowercase())
        });
    }
    crate::file_cache::invalidate(&path);
    match write_json_value(&path, &v) {
        Ok(()) => format!("已按 A–Z 排序 {provider} 的模型"),
        Err(e) => format!("排序失败：{e}"),
    }
}

pub fn delete_models(cfg: &mut CfgState, provider: &str, ids: &[String]) -> String {
    let agent = crate::agent_dir();
    let path = format!("{agent}/models.json");
    let mut v = match read_jsonc_value(&path) { Ok(v) => v, Err(e) => return format!("删除失败：{e}") };
    if let Some(models) = v.get_mut("providers").and_then(|p| p.get_mut(provider))
        .and_then(|p| p.get_mut("models")).and_then(|m| m.as_array_mut()) {
        models.retain(|m| !ids.iter().any(|id| m.get("id").and_then(|i| i.as_str()) == Some(id)));
    }
    cfg.texts.remove("model:selected");
    crate::file_cache::invalidate(&path);
    match write_json_value(&path, &v) {
        Ok(()) => format!("已删除 {} 个模型", ids.len()),
        Err(e) => format!("删除失败：{e}"),
    }
}

/// 填入模型信息: pi-web model-catalog algorithm (provider/base-url/
/// consensus over models.dev), fills empty fields only.
pub fn fill_model_info(cfg: &mut CfgState) -> String {
    let agent = crate::agent_dir();
    let cache = format!("{agent}/models-dev-cache.json");
    let fresh = std::fs::metadata(&cache).and_then(|m| m.modified()).ok()
        .and_then(|t| t.elapsed().ok()).map(|d| d.as_secs() < 86400).unwrap_or(false);
    if !fresh {
        let downloaded = crate::http::get_bytes("https://models.dev/api.json", 20)
            .and_then(|bytes| std::fs::write(&cache, bytes).ok());
        if downloaded.is_none() {
            return "填入失败：拉取 models.dev 失败".to_string();
        }
    }
    let Ok(text) = std::fs::read_to_string(&cache) else { return "填入失败：无目录缓存".to_string() };
    let Ok(v) = crate::lib::jsonc::parse_jsonc_config(&text) else { return "填入失败：目录解析失败".to_string() };
    let entries = crate::lib::model_catalog::flatten_models_dev_catalog(&v);
    let id = cfg.texts.get("model:sel:ID").cloned().unwrap_or_default();
    let (provider_hint, base_url) = cfg.texts.get("model:selected").cloned()
        .and_then(|sel| sel.split_once('/').map(|(p, _)| p.to_string()))
        .map(|prov| {
            let base = read_jsonc_value(&format!("{agent}/models.json")).ok()
                .and_then(|mv| mv.get("providers").and_then(|p| p.get(&prov))
                    .and_then(|p| p.get("baseUrl")).and_then(|b| b.as_str()).map(String::from))
                .unwrap_or_default();
            (prov, base)
        }).unwrap_or_default();
    let rec = crate::lib::model_catalog::recommend_model_catalog_preset(&entries, &id, &provider_hint, &base_url);
    if rec.exact_matches == 0 {
        return format!("models.dev 无 {id} 的精确记录");
    }
    let mut filled = 0;
    let mut set_empty = |cfg: &mut CfgState, key: &str, val: String| {
        let cur = cfg.texts.get(&format!("model:sel:{key}")).cloned().unwrap_or_default();
        if (cur.is_empty() || cur == "0") && !val.is_empty() {
            cfg.texts.insert(format!("model:sel:{key}"), val);
            filled += 1;
        }
    };
    if let Some(name) = &rec.preset.name { set_empty(cfg, "Name", name.clone()); }
    if let Some(n) = rec.preset.context_window { set_empty(cfg, "contextWindow", format!("{}", n as i64)); }
    if let Some(n) = rec.preset.max_tokens { set_empty(cfg, "maxTokens", format!("{}", n as i64)); }
    if let Some(cost) = &rec.preset.cost {
        set_empty(cfg, "cost:input", format!("{}", cost.input));
        set_empty(cfg, "cost:output", format!("{}", cost.output));
        set_empty(cfg, "cost:cacheRead", format!("{}", cost.cache_read));
        set_empty(cfg, "cost:cacheWrite", format!("{}", cost.cache_write));
    }
    if let Some(r) = rec.preset.reasoning {
        cfg.values.insert("model:sel:reasoning", if r { 1.0 } else { 0.0 });
    }
    if let Some(input) = &rec.preset.input {
        cfg.values.insert("model:sel:image", if input.iter().any(|x| x == "image") { 1.0 } else { 0.0 });
    }
    let price_note = match &rec.price {
        crate::lib::model_catalog::ModelCatalogPriceRecommendation::Reliable { method, support, total, .. } =>
            format!("价格 {}（{support}/{total}）", method.as_str()),
        crate::lib::model_catalog::ModelCatalogPriceRecommendation::Unreliable { reason, support, total } =>
            format!("价格不可靠 {}（{support}/{total}）未填", reason.as_str()),
    };
    format!("已填入 {filled} 个字段（{} 匹配 {} 条，{price_note}，保存后生效）",
        rec.metadata_method.as_str(), rec.exact_matches)
}

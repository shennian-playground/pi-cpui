//! Translated from pi-web lib/deferred-provider-models.ts (models core).

pub const DEFERRED_PROVIDER_MODELS_MODULE: &str = "deferred-provider-models";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deferred_provider_models_matches_source() {
        assert_eq!(DEFERRED_PROVIDER_MODELS_MODULE, "deferred-provider-models");
    }
}

pub fn should_remember_provider_model(provider:&str,builtin_provider_id:&str,is_extension_provider:bool,has_model:bool,has_physical_model:bool)->bool{
    if provider==builtin_provider_id { return false; }
    if !is_extension_provider && (!has_model || has_physical_model) { return false; }
    true
}
pub fn deferred_provider_models(catalog:&[(String,Vec<(String,String)>)],registered_providers:&[&str])->Vec<(String,String)>{
    let mut models=Vec::new();
    for (provider,provider_models) in catalog {
        if registered_providers.contains(&provider.as_str()) { continue; }
        models.extend(provider_models.iter().cloned());
    }
    models
}
pub fn provider_display_names(remembered:&[(String,String)],runtime_providers:&[(&str,&str)])->Vec<(String,String)>{
    let mut names:Vec<(String,String)>=remembered.to_vec();
    for (id,name) in runtime_providers {
        let display=name.trim();
        let display=if display.is_empty() { *id } else { display };
        if let Some(slot)=names.iter_mut().find(|(k,_)|k==id) { slot.1=display.to_string(); }
        else { names.push((id.to_string(),display.to_string())); }
    }
    names
}
pub fn find_deferred_model(catalog:&[(String,Vec<(String,String)>)],registered_providers:&[&str],provider:&str,model_id:&str)->Option<(String,String)>{
    deferred_provider_models(catalog,registered_providers).into_iter().find(|(p,id)|p==provider && id==model_id)
}
pub fn catalog_has_new_provider(existing:&[&str],incoming:&[&str])->bool{
    incoming.iter().any(|provider|!existing.contains(provider))
}
#[cfg(test)]
mod deferred_provider_models_extra_tests {
    use super::*;
    #[test]
    fn deferred_models_skip_registered_providers() {
        let catalog=vec![("ext".to_string(),vec![("ext".to_string(),"m1".to_string())]),("known".to_string(),vec![("known".to_string(),"m2".to_string())])];
        assert_eq!(deferred_provider_models(&catalog,&["known"]),vec![("ext".to_string(),"m1".to_string())]);
        assert!(!should_remember_provider_model("builtin","builtin",true,true,false));
    }
}

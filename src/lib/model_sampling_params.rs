//! Translated from pi-web lib/model-sampling-params.ts (model core).

pub const MODEL_SAMPLING_PARAMS_MODULE: &str = "model-sampling-params";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_sampling_params_matches_source() {
        assert_eq!(MODEL_SAMPLING_PARAMS_MODULE, "model-sampling-params");
    }
}

pub const SAMPLING_PARAMS_FIELDS: [&str;2] = ["samplingParams","samplingParamsByThinkingLevel"];
pub const SAMPLING_PARAMS_APIS: [&str;3] = ["openai-completions","openai-responses","azure-openai-responses"];
pub fn sampling_params_apply(api:Option<&str>)->bool{
    match api {
        None=>true,
        Some("")=>true,
        Some(api)=>SAMPLING_PARAMS_APIS.contains(&api),
    }
}
pub fn valid_sampling_params(field:&str,is_record:bool,level_values_are_records:&[Option<bool>])->bool{
    if !is_record { return false; }
    if field=="samplingParams" { return true; }
    level_values_are_records.iter().all(|value|value.unwrap_or(true))
}
pub fn sampling_params_error(model:&str,field:&str)->String{
    if field=="samplingParams" {
        format!("samplingParams of {model} must be a JSON object")
    } else {
        format!("samplingParamsByThinkingLevel of {model} must be a JSON object of objects per thinking level")
    }
}
#[cfg(test)]
mod model_sampling_params_extra_tests {
    use super::*;
    #[test]
    fn sampling_rules_match_source() {
        assert!(sampling_params_apply(None));
        assert!(sampling_params_apply(Some("openai-responses")));
        assert!(!sampling_params_apply(Some("anthropic-messages")));
        assert!(valid_sampling_params("samplingParamsByThinkingLevel",true,&[Some(true),None]));
        assert!(!valid_sampling_params("samplingParamsByThinkingLevel",true,&[Some(false)]));
    }
}

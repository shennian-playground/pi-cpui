//! Translated from pi-web app/api/models-config/route.ts (route core).
//!
//! GET — the stored models.json config, or a 422 when it cannot be read.
//! PUT — validate and write it, answering `{ success: true }`.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/models-config/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const MODELS_CONFIG_DYNAMIC: &str = "force-dynamic";

/// The success body: `{ success: true }`.
pub const MODELS_CONFIG_SUCCESS_KEY: &str = "success";

/// The GET statuses: a read error is 422, anything else 500.
pub const MODELS_CONFIG_GET_UNPROCESSABLE: u16 = 422;
pub const MODELS_CONFIG_GET_ERROR: u16 = 500;

/// The PUT statuses: a validation error is 400, a read error 409, anything
/// else 500.
pub const MODELS_CONFIG_PUT_BAD_REQUEST: u16 = 400;
pub const MODELS_CONFIG_PUT_CONFLICT: u16 = 409;
pub const MODELS_CONFIG_PUT_ERROR: u16 = 500;

/// The error kinds the two handlers distinguish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelsConfigErrorKind {
    /// `ModelsConfigReadError`.
    Read,
    /// `ContextWindowError` from `normalizeContextWindowOverrides`.
    ContextWindow,
    /// `ProviderEntryError` from `checkProviderEntries`.
    ProviderEntry,
    /// `ImageMaxBytesError` from `checkImageMaxBytes`.
    ImageMaxBytes,
    /// `SamplingParamsError` from `checkSamplingParams`.
    SamplingParams,
    /// Anything else, answered with `String(error)`.
    Other,
}

/// The GET answer status.
pub fn models_config_get_status(kind: ModelsConfigErrorKind) -> u16 {
    if kind == ModelsConfigErrorKind::Read {
        MODELS_CONFIG_GET_UNPROCESSABLE
    } else {
        MODELS_CONFIG_GET_ERROR
    }
}

/// The PUT answer status, in the catch's order: the four validation errors
/// first (400), then the read error (409), then anything else (500).
pub fn models_config_put_status(kind: ModelsConfigErrorKind) -> u16 {
    match kind {
        ModelsConfigErrorKind::ContextWindow
        | ModelsConfigErrorKind::ProviderEntry
        | ModelsConfigErrorKind::ImageMaxBytes
        | ModelsConfigErrorKind::SamplingParams => MODELS_CONFIG_PUT_BAD_REQUEST,
        ModelsConfigErrorKind::Read => MODELS_CONFIG_PUT_CONFLICT,
        ModelsConfigErrorKind::Other => MODELS_CONFIG_PUT_ERROR,
    }
}

/// The validation order the PUT applies to the parsed body, before writing:
/// `normalizeContextWindowOverrides`, `checkProviderEntries`,
/// `checkImageMaxBytes`, `checkSamplingParams`.
pub const MODELS_CONFIG_CHECKS: [&str; 4] = [
    "normalizeContextWindowOverrides",
    "checkProviderEntries",
    "checkImageMaxBytes",
    "checkSamplingParams",
];

/// `{ success: true }`.
pub fn models_config_success_body() -> Vec<(String, bool)> {
    vec![(MODELS_CONFIG_SUCCESS_KEY.to_string(), true)]
}

// TODO(untranslated): readModelsConfig/writeModelsConfig (lib/models-config-store.ts),
// normalizeContextWindowOverrides (lib/model-context.ts), checkProviderEntries
// (lib/model-provider-check.ts), checkImageMaxBytes (lib/model-image-limits.ts),
// checkSamplingParams (lib/model-sampling-params.ts), and NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn get_statuses() {
        assert_eq!(models_config_get_status(ModelsConfigErrorKind::Read), 422);
        assert_eq!(models_config_get_status(ModelsConfigErrorKind::Other), 500);
    }
    #[test]
    fn put_statuses() {
        assert_eq!(models_config_put_status(ModelsConfigErrorKind::ContextWindow), 400);
        assert_eq!(models_config_put_status(ModelsConfigErrorKind::ProviderEntry), 400);
        assert_eq!(models_config_put_status(ModelsConfigErrorKind::ImageMaxBytes), 400);
        assert_eq!(models_config_put_status(ModelsConfigErrorKind::SamplingParams), 400);
        assert_eq!(models_config_put_status(ModelsConfigErrorKind::Read), 409);
        assert_eq!(models_config_put_status(ModelsConfigErrorKind::Other), 500);
    }
    #[test]
    fn order_and_body() {
        assert_eq!(MODELS_CONFIG_CHECKS.len(), 4);
        assert_eq!(MODELS_CONFIG_CHECKS[0], "normalizeContextWindowOverrides");
        assert_eq!(MODELS_CONFIG_CHECKS[3], "checkSamplingParams");
        assert_eq!(models_config_success_body(), vec![(MODELS_CONFIG_SUCCESS_KEY.to_string(), true)]);
        assert_eq!(MODELS_CONFIG_DYNAMIC, "force-dynamic");
    }
}

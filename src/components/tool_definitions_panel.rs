//! Translated from pi-web components/ToolDefinitionsPanel.tsx (panel core).
//!
//! The tool definitions a session's model is sent: the declared tools on the
//! left, the selected tool's description, parameters and guidelines on the
//! right.

/// The component's name.
pub const TOOL_DEFINITIONS_PANEL_COMPONENT: &str = "ToolDefinitionsPanel";

/// The i18n keys the panel renders.
pub const TOOLS_KEY_TITLE: &str = "tools.title";
pub const TOOLS_KEY_DETAILS: &str = "tools.details";
pub const TOOLS_KEY_NO_TOOLS: &str = "tools.noTools";
pub const TOOLS_KEY_LOADING: &str = "tools.loading";
pub const TOOLS_KEY_LOAD: &str = "tools.load";
pub const TOOLS_KEY_DESCRIPTION: &str = "tools.description";
pub const TOOLS_KEY_PARAMETERS: &str = "tools.parameters";
pub const TOOLS_KEY_PARAMETER_COUNT: &str = "tools.parameterCount";
pub const TOOLS_KEY_REQUIRED: &str = "tools.required";
pub const TOOLS_KEY_OPTIONAL: &str = "tools.optional";
pub const TOOLS_KEY_ALLOWED_VALUES: &str = "tools.allowedValues";
pub const TOOLS_KEY_DEFAULT_VALUE: &str = "tools.defaultValue";
pub const TOOLS_KEY_NO_PARAMETERS: &str = "tools.noParameters";
pub const TOOLS_KEY_GUIDELINES: &str = "tools.guidelines";

/// The panel's class names.
pub const TOOL_DEFINITIONS_PANEL_CLASS: &str = "tool-definitions-panel";
pub const TOOL_DEFINITIONS_SIDEBAR_CLASS: &str = "tool-definitions-sidebar";
pub const TOOL_DEFINITIONS_LIST_CLASS: &str = "tool-definitions-list";
pub const TOOL_DEFINITIONS_ITEM_CLASS: &str = "tool-definitions-item";
pub const TOOL_DEFINITIONS_EMPTY_CLASS: &str = "tool-definitions-empty";
pub const TOOL_DEFINITION_DETAIL_CLASS: &str = "tool-definition-detail";
pub const TOOL_DEFINITION_SCROLL_CLASS: &str = "tool-definition-scroll";
pub const TOOL_DEFINITION_SECTION_CLASS: &str = "tool-definition-section";
pub const TOOL_DEFINITION_SECTION_LABEL_CLASS: &str = "tool-definition-section-label";
pub const TOOL_DEFINITION_DESCRIPTION_CLASS: &str = "tool-definition-description";
pub const TOOL_DEFINITION_FIELDS_CLASS: &str = "tool-definition-fields";
pub const TOOL_DEFINITION_FIELD_CLASS: &str = "tool-definition-field";
pub const TOOL_DEFINITION_FIELD_NAME_CLASS: &str = "tool-definition-field-name";
pub const TOOL_DEFINITION_FIELD_VALUE_CLASS: &str = "tool-definition-field-value";
pub const TOOL_DEFINITION_TYPE_CLASS: &str = "tool-definition-type";
pub const TOOL_DEFINITION_META_CLASS: &str = "tool-definition-meta";
pub const TOOL_DEFINITION_NO_PARAMETERS_CLASS: &str = "tool-definition-no-parameters";
pub const TOOL_DEFINITION_GUIDELINES_CLASS: &str = "tool-definition-guidelines";
pub const TOOL_DEFINITION_REQUIRED_CLASS: &str = "required";

/// A JSON value, as the schema reader sees it.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    /// JS `undefined`.
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    /// An object or an array, already serialized by the caller.
    Composite(String),
}

impl JsonValue {
    /// `typeof value` — JS's type names.
    pub fn typeof_js(&self) -> &'static str {
        match self {
            JsonValue::Undefined => "undefined",
            JsonValue::Null => "object",
            JsonValue::Bool(_) => "boolean",
            JsonValue::Number(_) => "number",
            JsonValue::String(_) => "string",
            JsonValue::Composite(_) => "object",
        }
    }
}

/// `JSON.stringify`-shaped text for the values Rust can print.
fn json_text(value: &JsonValue) -> String {
    match value {
        JsonValue::Undefined => String::new(),
        JsonValue::Null => "null".to_string(),
        JsonValue::Bool(true) => "true".to_string(),
        JsonValue::Bool(false) => "false".to_string(),
        JsonValue::Number(number) => format_js_number(*number),
        JsonValue::String(text) => text.clone(),
        JsonValue::Composite(text) => text.clone(),
    }
}

/// `String(number)` for the values a schema carries: no trailing `.0`.
fn format_js_number(number: f64) -> String {
    if number.fract() == 0.0 && number.abs() < 1e21 {
        format!("{}", number as i64)
    } else {
        format!("{}", number)
    }
}

/// `formatValue(value)`: a string is itself, undefined is empty, anything else
/// is its JSON text.
pub fn format_value(value: &JsonValue) -> String {
    match value {
        JsonValue::String(text) => text.clone(),
        JsonValue::Undefined => String::new(),
        other => json_text(other),
    }
}

/// The value's type when an `enum` carries no `type`:
/// `value === null ? "null" : typeof value`.
pub fn enum_type_name(value: &JsonValue) -> &'static str {
    if *value == JsonValue::Null {
        "null"
    } else {
        value.typeof_js()
    }
}

/// `type`: a single string or a list.
#[derive(Debug, Clone, PartialEq)]
pub enum SchemaTypeValue {
    One(String),
    Many(Vec<JsonValue>),
}

/// A JSON Schema object, as much as the panel reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Schema {
    pub any_of: Option<Vec<Schema>>,
    pub one_of: Option<Vec<Schema>>,
    pub const_value: Option<JsonValue>,
    pub enum_values: Option<Vec<JsonValue>>,
    pub type_value: Option<SchemaTypeValue>,
    pub ref_value: Option<String>,
    pub items: Option<Box<Schema>>,
    pub description: Option<String>,
    pub default: Option<JsonValue>,
}

/// `formatSchemaType(schema)`.
pub fn format_schema_type(schema: &Schema) -> String {
    let variants = schema.any_of.as_ref().or(schema.one_of.as_ref());
    if let Some(variants) = variants {
        let mut values: Vec<String> = Vec::new();
        for variant in variants {
            let value = format_schema_type(variant);
            if !values.contains(&value) {
                values.push(value);
            }
        }
        return values.join(" | ");
    }

    if let Some(const_value) = &schema.const_value {
        return format_value(const_value);
    }

    if let Some(enum_values) = &schema.enum_values {
        if !enum_values.is_empty() && schema.type_value.is_none() {
            let mut types: Vec<&'static str> = Vec::new();
            for value in enum_values {
                let name = enum_type_name(value);
                if !types.contains(&name) {
                    types.push(name);
                }
            }
            return types.join(" | ");
        }
    }

    let type_name = match &schema.type_value {
        Some(SchemaTypeValue::Many(values)) => values
            .iter()
            .filter_map(|value| match value {
                JsonValue::String(text) => Some(text.clone()),
                _ => None,
            })
            .collect::<Vec<String>>()
            .join(" | "),
        Some(SchemaTypeValue::One(text)) => text.clone(),
        None => match &schema.ref_value {
            Some(reference) => reference.split('/').next_back().unwrap_or("").to_string(),
            None => "unknown".to_string(),
        },
    };

    if type_name == "array" {
        let item_type = match &schema.items {
            Some(items) => format_schema_type(items),
            None => "unknown".to_string(),
        };
        return format!("{}[]", item_type);
    }
    type_name
}

/// One parameter of a tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParameterField {
    pub name: String,
    pub field_type: String,
    pub description: Option<String>,
    pub required: bool,
    pub allowed_values: Option<String>,
    pub default_value: Option<String>,
}

/// `getToolParameterFields(parameters)` — the properties in their declared
/// order, with the required names from the sibling `required` list.
pub fn get_tool_parameter_fields(
    properties: Option<&[(String, Schema)]>,
    required: Option<&[String]>,
) -> Vec<ParameterField> {
    let Some(properties) = properties else {
        return Vec::new();
    };
    properties
        .iter()
        .map(|(name, schema)| ParameterField {
            name: name.clone(),
            field_type: format_schema_type(schema),
            description: schema.description.clone(),
            required: required.is_some_and(|required| required.iter().any(|item| item == name)),
            allowed_values: schema
                .enum_values
                .as_ref()
                .map(|values| values.iter().map(format_value).collect::<Vec<String>>().join(", ")),
            default_value: match &schema.default {
                Some(default) => Some(format_value(default)),
                None => None,
            },
        })
        .collect()
}

/// A tool as the panel lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolEntry {
    pub name: String,
    pub description: Option<String>,
    pub parameters: Option<Vec<(String, Schema)>>,
    pub required: Option<Vec<String>>,
    pub prompt_guidelines: Option<Vec<String>>,
    /// `active`.
    pub active: bool,
    /// `declarationHidden`.
    pub declaration_hidden: bool,
}

/// What the model is sent: under codemode's "only" mode the active built-in
/// tools are reached from scripts, and codemode's description lists them.
pub fn declared_tools(tools: Option<&[ToolEntry]>) -> Option<Vec<&ToolEntry>> {
    tools.map(|tools| {
        tools
            .iter()
            .filter(|tool| tool.active && !tool.declaration_hidden)
            .collect()
    })
}

/// The selection after a load: the current name while it is still declared, else
/// the first tool, else nothing.
pub fn selected_tool_name(declared: Option<&[&ToolEntry]>, current: Option<&str>) -> Option<String> {
    let Some(declared) = declared else {
        return None;
    };
    if let Some(current) = current {
        if declared.iter().any(|tool| tool.name == current) {
            return Some(current.to_string());
        }
    }
    declared.first().map(|tool| tool.name.clone())
}

/// The tool whose details are shown: the selected one, else the first, else
/// none.
pub fn selected_tool<'a>(
    declared: Option<&[&'a ToolEntry]>,
    name: Option<&str>,
) -> Option<&'a ToolEntry> {
    let declared = declared?;
    let found = name.and_then(|name| declared.iter().copied().find(|tool| tool.name == name));
    found.or_else(|| declared.first().copied())
}

/// The sidebar's message when no tool is listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolListMessage {
    /// `tools.noTools` — the tools are known, and none is declared.
    NoTools,
    /// `tools.loading` — still loading.
    Loading,
    /// `tools.load` — nothing loaded yet.
    Load,
}

pub fn tool_list_message(has_tools: bool, loading: bool) -> Option<ToolListMessage> {
    if has_tools {
        return None;
    }
    Some(if loading {
        ToolListMessage::Loading
    } else {
        ToolListMessage::Load
    })
}

/// The detail pane's message: `declaredTools ? noTools : loading ? loading :
/// load` — once the tools are known an empty list means none is declared.
pub fn tool_detail_message(declared_known: bool, loading: bool) -> Option<ToolListMessage> {
    if declared_known {
        return Some(ToolListMessage::NoTools);
    }
    Some(if loading {
        ToolListMessage::Loading
    } else {
        ToolListMessage::Load
    })
}

/// The message's i18n key.
pub fn tool_list_message_key(message: ToolListMessage) -> &'static str {
    match message {
        ToolListMessage::NoTools => TOOLS_KEY_NO_TOOLS,
        ToolListMessage::Loading => TOOLS_KEY_LOADING,
        ToolListMessage::Load => TOOLS_KEY_LOAD,
    }
}

/// A sidebar item's class: `tool-definitions-item`, plus `selected`.
pub fn tool_item_class(selected: bool) -> String {
    if selected {
        format!("{} selected", TOOL_DEFINITIONS_ITEM_CLASS)
    } else {
        TOOL_DEFINITIONS_ITEM_CLASS.to_string()
    }
}

/// The field's required badge class: `required` only for a required parameter.
pub fn field_required_class(required: bool) -> Option<&'static str> {
    if required {
        Some(TOOL_DEFINITION_REQUIRED_CLASS)
    } else {
        None
    }
}

/// The required badge's key.
pub fn field_required_key(required: bool) -> &'static str {
    if required {
        TOOLS_KEY_REQUIRED
    } else {
        TOOLS_KEY_OPTIONAL
    }
}

// TODO(untranslated): the JSX tree, `useState`/`useEffect`/`useMemo` and the
// `Translate` function — React rendering is not translated here.

#[cfg(test)]
mod tests {
    use super::*;

    fn string_schema() -> Schema {
        Schema {
            type_value: Some(SchemaTypeValue::One("string".to_string())),
            ..Schema::default()
        }
    }

    #[test]
    fn tool_definitions_panel_matches_source() {
        assert_eq!(TOOL_DEFINITIONS_PANEL_COMPONENT, "ToolDefinitionsPanel");
        assert_eq!(TOOL_DEFINITIONS_PANEL_CLASS, "tool-definitions-panel");
    }
    #[test]
    fn values() {
        assert_eq!(format_value(&JsonValue::String("a".to_string())), "a");
        assert_eq!(format_value(&JsonValue::Undefined), "");
        assert_eq!(format_value(&JsonValue::Null), "null");
        assert_eq!(format_value(&JsonValue::Bool(true)), "true");
        assert_eq!(format_value(&JsonValue::Number(3.0)), "3");
        assert_eq!(format_value(&JsonValue::Number(3.5)), "3.5");
        assert_eq!(
            format_value(&JsonValue::Composite("{\"a\":1}".to_string())),
            "{\"a\":1}"
        );
        assert_eq!(enum_type_name(&JsonValue::Null), "null");
        assert_eq!(enum_type_name(&JsonValue::String("x".to_string())), "string");
        assert_eq!(enum_type_name(&JsonValue::Composite("[]".to_string())), "object");
    }
    #[test]
    fn schema_types() {
        assert_eq!(format_schema_type(&string_schema()), "string");
        assert_eq!(format_schema_type(&Schema::default()), "unknown");
        assert_eq!(
            format_schema_type(&Schema {
                const_value: Some(JsonValue::String("fixed".to_string())),
                ..Schema::default()
            }),
            "fixed"
        );
        // anyOf wins over oneOf, duplicates collapse.
        assert_eq!(
            format_schema_type(&Schema {
                any_of: Some(vec![string_schema(), string_schema()]),
                one_of: Some(vec![Schema {
                    type_value: Some(SchemaTypeValue::One("number".to_string())),
                    ..Schema::default()
                }]),
                ..Schema::default()
            }),
            "string"
        );
        assert_eq!(
            format_schema_type(&Schema {
                one_of: Some(vec![string_schema(), Schema {
                    type_value: Some(SchemaTypeValue::One("number".to_string())),
                    ..Schema::default()
                }]),
                ..Schema::default()
            }),
            "string | number"
        );
        // An enum without a type reads as the union of its value types.
        assert_eq!(
            format_schema_type(&Schema {
                enum_values: Some(vec![
                    JsonValue::String("a".to_string()),
                    JsonValue::Number(1.0),
                    JsonValue::Null,
                ]),
                ..Schema::default()
            }),
            "string | number | null"
        );
        // A type list keeps only its strings.
        assert_eq!(
            format_schema_type(&Schema {
                type_value: Some(SchemaTypeValue::Many(vec![
                    JsonValue::String("string".to_string()),
                    JsonValue::Number(1.0),
                    JsonValue::String("null".to_string()),
                ])),
                ..Schema::default()
            }),
            "string | null"
        );
        assert_eq!(
            format_schema_type(&Schema {
                ref_value: Some("#/definitions/Thing".to_string()),
                ..Schema::default()
            }),
            "Thing"
        );
        assert_eq!(
            format_schema_type(&Schema {
                type_value: Some(SchemaTypeValue::One("array".to_string())),
                items: Some(Box::new(string_schema())),
                ..Schema::default()
            }),
            "string[]"
        );
        assert_eq!(
            format_schema_type(&Schema {
                type_value: Some(SchemaTypeValue::One("array".to_string())),
                ..Schema::default()
            }),
            "unknown[]"
        );
    }
    #[test]
    fn parameter_fields() {
        let properties = vec![
            (
                "path".to_string(),
                Schema {
                    description: Some("where".to_string()),
                    enum_values: Some(vec![
                        JsonValue::String("a".to_string()),
                        JsonValue::String("b".to_string()),
                    ]),
                    default: Some(JsonValue::String("a".to_string())),
                    ..string_schema()
                },
            ),
            ("limit".to_string(), Schema {
                type_value: Some(SchemaTypeValue::One("number".to_string())),
                ..Schema::default()
            }),
        ];
        let required = vec!["path".to_string(), "missing".to_string()];
        let fields = get_tool_parameter_fields(Some(&properties), Some(&required));
        assert_eq!(fields.len(), 2);
        assert_eq!(fields[0].name, "path");
        assert_eq!(fields[0].field_type, "string");
        assert_eq!(fields[0].description.as_deref(), Some("where"));
        assert!(fields[0].required);
        assert_eq!(fields[0].allowed_values.as_deref(), Some("a, b"));
        assert_eq!(fields[0].default_value.as_deref(), Some("a"));
        assert!(!fields[1].required);
        assert_eq!(fields[1].allowed_values, None);
        assert_eq!(fields[1].default_value, None);
        assert!(get_tool_parameter_fields(None, None).is_empty());
    }
    #[test]
    fn declared_tools_and_selection() {
        let tools = vec![
            ToolEntry {
                name: "hidden".to_string(),
                description: None,
                parameters: None,
                required: None,
                prompt_guidelines: None,
                active: true,
                declaration_hidden: true,
            },
            ToolEntry {
                name: "inactive".to_string(),
                description: None,
                parameters: None,
                required: None,
                prompt_guidelines: None,
                active: false,
                declaration_hidden: false,
            },
            ToolEntry {
                name: "read".to_string(),
                description: Some("reads".to_string()),
                parameters: None,
                required: None,
                prompt_guidelines: None,
                active: true,
                declaration_hidden: false,
            },
        ];
        let declared = declared_tools(Some(&tools)).unwrap();
        assert_eq!(declared.len(), 1);
        assert_eq!(declared[0].name, "read");
        assert_eq!(declared_tools(None), None);
        assert_eq!(selected_tool_name(Some(&declared), Some("read")).as_deref(), Some("read"));
        assert_eq!(selected_tool_name(Some(&declared), Some("gone")).as_deref(), Some("read"));
        assert_eq!(selected_tool_name(Some(&[]), Some("read")), None);
        assert_eq!(selected_tool_name(None, Some("read")), None);
        assert_eq!(selected_tool(Some(&declared), Some("gone")).unwrap().name, "read");
        assert_eq!(selected_tool(Some(&[]), None), None);
        assert_eq!(selected_tool(None, None), None);
    }
    #[test]
    fn messages() {
        assert_eq!(tool_list_message(true, false), None);
        assert_eq!(tool_list_message(false, true), Some(ToolListMessage::Loading));
        assert_eq!(tool_list_message(false, false), Some(ToolListMessage::Load));
        assert_eq!(tool_detail_message(true, true), Some(ToolListMessage::NoTools));
        assert_eq!(tool_detail_message(false, true), Some(ToolListMessage::Loading));
        assert_eq!(tool_detail_message(false, false), Some(ToolListMessage::Load));
        assert_eq!(tool_list_message_key(ToolListMessage::NoTools), "tools.noTools");
        assert_eq!(tool_list_message_key(ToolListMessage::Loading), "tools.loading");
        assert_eq!(tool_list_message_key(ToolListMessage::Load), "tools.load");
        assert_eq!(tool_item_class(true), "tool-definitions-item selected");
        assert_eq!(tool_item_class(false), "tool-definitions-item");
        assert_eq!(field_required_class(true), Some("required"));
        assert_eq!(field_required_class(false), None);
        assert_eq!(field_required_key(true), "tools.required");
        assert_eq!(field_required_key(false), "tools.optional");
    }
}

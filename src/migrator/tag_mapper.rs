use serde_json::Value;
use crate::config::TagMapping;

pub fn extract_tags_from_mappings(
    transaction_json: &Value,
    mappings: &[TagMapping],
) -> Vec<String> {
    mappings.iter()
        .filter(|mapping| is_valid_transaction_type(transaction_json, mapping))
        .filter_map(|mapping| extract_value_from_path(transaction_json, &mapping.json_path)
            .map(|value| format_tag(value, &mapping.tag_prefix)))
        .collect()
}

fn is_valid_transaction_type(transaction_json: &Value, mapping: &TagMapping) -> bool {
    if mapping.valid_transaction_types.is_empty() {
        return true; // If no transaction types specified, allow all
    }
    
    if let Some(transaction_type) = extract_value_from_path(transaction_json, "attributes.transactionType") {
        mapping.valid_transaction_types.contains(&transaction_type)
    } else {
        false // If transactionType field is missing, don't apply the mapping
    }
}

fn extract_value_from_path(json: &Value, path: &str) -> Option<String> {
    path.split('.').fold(Some(json), |current, key| {
        current?.get(key)
    })?.as_str().map(String::from)
}

fn format_tag(value: String, prefix: &Option<String>) -> String {
    match prefix {
        Some(p) => format!("{}{}", p, value),
        None => value,
    }
}
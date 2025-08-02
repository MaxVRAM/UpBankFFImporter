use serde_json::Value;
use std::fs;

// Import the modules directly since this is a binary in the same crate
use up_bank_fidi::config::TagMapping;
use up_bank_fidi::migrator::tag_mapper;

fn main() {
    // Load the example JSON
    let json_content = fs::read_to_string("transfer-api-example.json")
        .expect("Failed to read transfer-api-example.json");
    
    let api_response: Value = serde_json::from_str(&json_content)
        .expect("Failed to parse JSON");

    // Test different tag mapping configurations
    println!("=== Testing Tag Mapping Feature ===\n");

    // Test 1: Mapping performingCustomer.displayName for Transfer transactions only
    let transfer_mapping = TagMapping {
        json_path: "attributes.performingCustomer.displayName".to_string(),
        tag_prefix: Some("transfer:".to_string()),
        valid_transaction_types: vec!["Transfer".to_string()],
    };

    // Test 2: Mapping performingCustomer.displayName for all transactions
    let all_mapping = TagMapping {
        json_path: "attributes.performingCustomer.displayName".to_string(),
        tag_prefix: Some("customer:".to_string()),
        valid_transaction_types: vec![], // Empty = all types
    };

    // Test 3: Mapping rawText for Purchase transactions only
    let purchase_mapping = TagMapping {
        json_path: "attributes.rawText".to_string(),
        tag_prefix: Some("merchant:".to_string()),
        valid_transaction_types: vec!["Purchase".to_string()],
    };

    if let Some(transactions) = api_response["data"].as_array() {
        for (i, transaction) in transactions.iter().enumerate() {
            let transaction_type = transaction["attributes"]["transactionType"]
                .as_str()
                .unwrap_or("null");
            let description = transaction["attributes"]["description"]
                .as_str()
                .unwrap_or("No description");

            println!("Transaction {}: {} (Type: {})", i + 1, description, transaction_type);

            // Test transfer mapping
            let transfer_tags = tag_mapper::extract_tags_from_mappings(
                transaction, 
                &[transfer_mapping.clone()]
            );
            println!("  Transfer mapping tags: {:?}", transfer_tags);

            // Test all mapping
            let all_tags = tag_mapper::extract_tags_from_mappings(
                transaction, 
                &[all_mapping.clone()]
            );
            println!("  All mapping tags: {:?}", all_tags);

            // Test purchase mapping
            let purchase_tags = tag_mapper::extract_tags_from_mappings(
                transaction, 
                &[purchase_mapping.clone()]
            );
            println!("  Purchase mapping tags: {:?}", purchase_tags);

            println!();
        }
    }

    // Test with config from settings-template.yaml
    println!("=== Testing with settings-template.yaml config ===\n");
    
    let template_mapping = TagMapping {
        json_path: "attributes.performingCustomer.displayName".to_string(),
        tag_prefix: Some("transfer:".to_string()),
        valid_transaction_types: vec!["Transfer".to_string()],
    };

    if let Some(transactions) = api_response["data"].as_array() {
        let transfer_transactions: Vec<_> = transactions.iter()
            .filter(|t| t["attributes"]["transactionType"].as_str() == Some("Transfer"))
            .collect();

        println!("Found {} Transfer transactions:", transfer_transactions.len());
        
        for transaction in transfer_transactions {
            let description = transaction["attributes"]["description"]
                .as_str()
                .unwrap_or("No description");
            
            let tags = tag_mapper::extract_tags_from_mappings(
                transaction, 
                &[template_mapping.clone()]
            );
            
            println!("  {}: {:?}", description, tags);
        }
    }
}
use aws_config::meta::region::RegionProviderChain;
use aws_config::SdkConfig;
use aws_sdk_bedrock as bedrock;
use bedrock::model::FoundationModelSummary;
use tokio;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load AWS configuration (credentials, region, etc.)
    // Here we force region to us-west-2, but you could get it from env or default provider
    let region_provider = RegionProviderChain::first_try("us-west-2")
        .or_default_provider()
        .or_else("us-west-2");
    let shared_config = aws_config::from_env()
        .region(region_provider)
        .load()
        .await;

    // Create a Bedrock client
    let client = bedrock::Client::new(&shared_config);

    // Call list_foundation_models
    let resp = client
        .list_foundation_models()
        .send()
        .await?;

    // Collect the “Claude” models
    let mut claude_models: Vec<FoundationModelSummary> = Vec::new();
    if let Some(summaries) = resp.model_summaries() {
        for model in summaries {
            if let Some(name) = model.model_name() {
                // case-insensitive check for "claude"
                if name.to_lowercase().contains("claude") {
                    // Clone or collect the needed pieces
                    claude_models.push(model.clone());
                }
            }
        }
    }

    if !claude_models.is_empty() {
        println!("Found the following Claude models:");
        for model in &claude_models {
            println!("- Name: {}", model.model_name().unwrap_or_default());
            println!("- Provider: {}", model.provider_name().unwrap_or_default());
            println!("- ARN: {}", model.model_arn().unwrap_or_default());
            println!();
        }
    } else {
        println!("No Claude models found in your account.");
    }

    Ok(())
}

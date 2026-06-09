mod cache;
mod config;
mod provider;

use clap::{Parser, Subcommand};
use provider::{ChatMessage, Provider, ProviderConfig};
use std::io::{self, Read};

#[derive(Parser, Debug)]
#[command(name = "opipe", bin_name = "opipe")]
#[command(about = "Unix pipes for local LLMs. cat file | opipe summarize")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    #[arg(long, global = true, help = "Override model")]
    model: Option<String>,
    #[arg(long, global = true, help = "Override endpoint")]
    endpoint: Option<String>,
    #[arg(long, global = true, help = "Custom system prompt")]
    system_prompt: Option<String>,
    #[arg(long, global = true, help = "Sampling temperature")]
    temperature: Option<f32>,
    #[arg(long, global = true, help = "Enable SQLite response cache")]
    cache: bool,
    #[arg(long, global = true, help = "Disable cache")]
    no_cache: bool,
    #[arg(long, global = true, help = "Output valid JSON")]
    json: bool,
}

#[derive(Subcommand, Debug, Clone)]
enum Commands {
    #[command(about = "Summarize stdin text")]
    Summarize,
    #[command(about = "Code review stdin (expects diff/code)")]
    Review,
    #[command(about = "Extract structured JSON from stdin")]
    Json {
        #[arg(long, help = "Schema hint for JSON extraction")]
        schema: Option<String>,
    },
    #[command(about = "Convert stdin to bullet points")]
    Bullets,
    #[command(about = "Clean up transcript text")]
    Transcript,
    #[command(about = "Fix grammar in stdin")]
    FixGrammar,
}

fn system_prompt_for(cmd: &Commands) -> String {
    match cmd {
        Commands::Summarize => "Summarize the following text concisely.".into(),
        Commands::Review => "Review the following code or diff. Identify bugs, style issues, and suggest improvements.".into(),
        Commands::Json { .. } => "Extract structured data from the following text as JSON.".into(),
        Commands::Bullets => "Convert the following text into clear bullet points.".into(),
        Commands::Transcript => "Clean up the following transcript. Remove filler words, fix punctuation, and improve readability.".into(),
        Commands::FixGrammar => "Fix grammar and spelling in the following text. Preserve the original meaning and tone.".into(),
    }
}

fn build_user_prompt(input: String, cmd: &Commands) -> String {
    match cmd {
        Commands::Json { schema } => {
            let mut prompt = input;
            if let Some(s) = schema {
                prompt.push_str(&format!("\n\nSchema hint: {}", s));
            }
            prompt
        }
        _ => input,
    }
}

fn format_output(response: String, force_json: bool) -> Result<String, Box<dyn std::error::Error>> {
    if force_json {
        match serde_json::from_str::<serde_json::Value>(&response) {
            Ok(v) => Ok(serde_json::to_string_pretty(&v)?),
            Err(_) => {
                eprintln!("Warning: response is not valid JSON");
                Ok(response)
            }
        }
    } else {
        Ok(response)
    }
}

async fn call_provider(
    provider: &Provider,
    system: &str,
    user: &str,
    temperature: Option<f32>,
) -> Result<String, Box<dyn std::error::Error>> {
    let messages = vec![ChatMessage::system(system), ChatMessage::user(user)];
    provider.chat(&messages, temperature).await
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;

    if input.trim().is_empty() {
        return Err("No input provided via stdin".into());
    }

    let cfg = config::load_config("ollama-pipe", config::Config::default());
    let provider_cfg = ProviderConfig {
        name: "local".into(),
        endpoint: cli
            .endpoint
            .or(cfg.endpoint)
            .unwrap_or_else(|| "http://localhost:11434/v1".into()),
        api_key_env_var: cfg.api_key_env_var,
        model: cli
            .model
            .or(cfg.model)
            .unwrap_or_else(|| "llama3.2".into()),
    };
    let provider = Provider::new(provider_cfg);

    let system_prompt = cli
        .system_prompt
        .unwrap_or_else(|| system_prompt_for(&cli.command));
    let user_prompt = build_user_prompt(input, &cli.command);

    let cache_enabled = cli.cache && !cli.no_cache;
    let cache = if cache_enabled {
        Some(cache::Cache::open()?)
    } else {
        None
    };

    let cache_key = cache::Cache::cache_key(&provider.config().model, &system_prompt, &user_prompt);

    let response = if let Some(ref c) = cache {
        if let Some(cached) = c.get(&cache_key)? {
            cached
        } else {
            let res = call_provider(&provider, &system_prompt, &user_prompt, cli.temperature).await?;
            c.set(&cache_key, &res)?;
            res
        }
    } else {
        call_provider(&provider, &system_prompt, &user_prompt, cli.temperature).await?
    };

    let force_json = cli.json || matches!(cli.command, Commands::Json { .. });
    let output = format_output(response, force_json)?;
    println!("{}", output.trim());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_prompts() {
        assert_eq!(
            system_prompt_for(&Commands::Summarize),
            "Summarize the following text concisely."
        );
        assert_eq!(
            system_prompt_for(&Commands::Review),
            "Review the following code or diff. Identify bugs, style issues, and suggest improvements."
        );
        assert_eq!(
            system_prompt_for(&Commands::Json { schema: None }),
            "Extract structured data from the following text as JSON."
        );
    }

    #[test]
    fn test_build_user_prompt_with_schema() {
        let input = "some text".into();
        let cmd = Commands::Json {
            schema: Some("{date, amount}".into()),
        };
        let prompt = build_user_prompt(input, &cmd);
        assert!(prompt.contains("Schema hint"));
        assert!(prompt.contains("{date, amount}"));
    }

    #[test]
    fn test_build_user_prompt_without_schema() {
        let input = "hello world".into();
        let cmd = Commands::Summarize;
        let prompt = build_user_prompt(input, &cmd);
        assert_eq!(prompt, "hello world");
    }

    #[test]
    fn test_format_output_json_valid() {
        let raw = r#"{"key": "value"}"#.into();
        let out = format_output(raw, true).unwrap();
        assert!(out.contains("\"key\""));
        assert!(out.contains("\"value\""));
    }

    #[test]
    fn test_format_output_json_invalid_warns() {
        let raw = "not json".into();
        let out = format_output(raw, true).unwrap();
        assert_eq!(out, "not json");
    }

    #[test]
    fn test_format_output_plain() {
        let raw = "plain text".into();
        let out = format_output(raw, false).unwrap();
        assert_eq!(out, "plain text");
    }

    #[test]
    fn test_cache_hit_logic() {
        let cache = cache::Cache::open().unwrap();
        let key = cache::Cache::cache_key("m", "s", "u");
        cache.set(&key, "cached_value").unwrap();
        let hit = cache.get(&key).unwrap();
        assert_eq!(hit, Some("cached_value".to_string()));
    }
}

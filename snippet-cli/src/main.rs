use clap::{Parser, Subcommand};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "snippet", about = "A CLI tool for managing code snippets")]
struct Cli {
    #[arg(long, env = "SNIPPET_SERVER", default_value = "http://localhost:3000")]
    server: String,
    
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        title: String,
        content: String,
        #[arg(short, long, num_args = 0..)]
        tags: Vec<String>,
    },
    Search {
        query: String,
    },
    Tag {
        tag: String,
    },
    List,
    Get {
        id: u32,
    },
    Delete {
        id: u32,
    },
}

#[derive(Debug, Deserialize)]
struct Snippet {
    id: u32,
    title: String,
    content: String,
    tags: Vec<String>,
    created_at: String,
}

#[derive(Serialize)]
struct AddSnippet {
    title: String,
    content: String,
    tags: Vec<String>,
}

fn get_cache_path() -> PathBuf {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    home.join(".snippets_cache.json")
}

const TAG_MAX_LENGTH: usize = 255;

fn validate_tags(tags: &[String]) -> Result<(), String> {
    for tag in tags {
        let trimmed = tag.trim();
        if trimmed.is_empty() {
            return Err("Tag cannot be empty or whitespace only".to_string());
        }
        if trimmed.len() > TAG_MAX_LENGTH {
            return Err(format!("Tag '{}' exceeds maximum length of {} characters", trimmed, TAG_MAX_LENGTH));
        }
    }
    Ok(())
}

async fn fetch_snippets(client: &Client, server: &str) -> Result<Vec<Snippet>, String> {
    let res = client.get(format!("{}/api/snippets", server))
        .send()
        .await
        .map_err(|e| format!("Failed to fetch snippets: {}", e))?;
    
    res.json().await.map_err(|e| format!("Failed to parse response: {}", e))
}

async fn add_snippet(client: &Client, server: &str, title: &str, content: &str, tags: &[String]) -> Result<Snippet, String> {
    let snippet = AddSnippet {
        title: title.to_string(),
        content: content.to_string(),
        tags: tags.to_vec(),
    };
    
    let res = client.post(format!("{}/api/snippets", server))
        .json(&snippet)
        .send()
        .await
        .map_err(|e| format!("Failed to add snippet: {}", e))?;
    
    res.json().await.map_err(|e| format!("Failed to parse response: {}", e))
}

async fn search_snippets(client: &Client, server: &str, query: &str) -> Result<Vec<Snippet>, String> {
    let res = client.get(format!("{}/api/snippets?search={}", server, query))
        .send()
        .await
        .map_err(|e| format!("Failed to search snippets: {}", e))?;
    
    res.json().await.map_err(|e| format!("Failed to parse response: {}", e))
}

async fn get_by_tag(client: &Client, server: &str, tag: &str) -> Result<Vec<Snippet>, String> {
    let res = client.get(format!("{}/api/snippets?tag={}", server, tag))
        .send()
        .await
        .map_err(|e| format!("Failed to get snippets by tag: {}", e))?;
    
    res.json().await.map_err(|e| format!("Failed to parse response: {}", e))
}

async fn get_snippet(client: &Client, server: &str, id: u32) -> Result<Snippet, String> {
    let res = client.get(format!("{}/api/snippets/{}", server, id))
        .send()
        .await
        .map_err(|e| format!("Failed to fetch snippet: {}", e))?;
    
    res.json().await.map_err(|e| format!("Failed to parse response: {}", e))
}

async fn delete_snippet(client: &Client, server: &str, id: u32) -> Result<(), String> {
    let res = client.delete(format!("{}/api/snippets/{}", server, id))
        .send()
        .await
        .map_err(|e| format!("Failed to delete snippet: {}", e))?;
    
    if res.status().is_success() {
        Ok(())
    } else {
        Err("Failed to delete snippet".to_string())
    }
}

fn cache_snippets(snippets: &[Snippet]) -> Result<(), String> {
    let path = get_cache_path();
    let json = serde_json::to_string_pretty(snippets)
        .map_err(|e| format!("Failed to serialize snippets: {}", e))?;
    
    fs::write(&path, json)
        .map_err(|e| format!("Failed to write cache: {}", e))
}

fn load_cache() -> Option<Vec<Snippet>> {
    let path = get_cache_path();
    if !path.exists() {
        return None;
    }
    
    let content = fs::read_to_string(&path).ok()?;
    serde_json::from_str(&content).ok()
}

fn print_snippets(snippets: &[Snippet]) {
    for snippet in snippets {
        println!("\x1b[1;34m{}\x1b[0m", snippet.title);
        println!("ID: {}", snippet.id);
        if !snippet.tags.is_empty() {
            println!("Tags: {}", snippet.tags.join(", "));
        }
        println!("Created: {}", snippet.created_at);
        println!("\x1b[0;32m{}\x1b[0m\n", snippet.content);
    }
}

#[tokio::main]
async fn main() -> Result<(), String> {
    let cli = Cli::parse();
    let client = Client::new();
    
    match cli.command {
        Commands::Add { title, content, tags } => {
            let trimmed_title = title.trim();
            let trimmed_content = content.trim();
            
            if trimmed_title.is_empty() {
                return Err("Title cannot be empty or whitespace only".to_string());
            }
            
            if trimmed_content.is_empty() {
                return Err("Content cannot be empty or whitespace only".to_string());
            }
            
            if let Err(e) = validate_tags(&tags) {
                return Err(e);
            }
            
            let snippet = add_snippet(&client, &cli.server, trimmed_title, trimmed_content, &tags).await?;
            println!("Snippet added successfully!");
            println!("ID: {}", snippet.id);
            
            let mut all_snippets = fetch_snippets(&client, &cli.server).await?;
            cache_snippets(&all_snippets)?;
        }
        
        Commands::Search { query } => {
            let snippets = search_snippets(&client, &cli.server, &query).await?;
            if snippets.is_empty() {
                println!("No snippets found matching '{}'", query);
            } else {
                print_snippets(&snippets);
            }
        }
        
        Commands::Tag { tag } => {
            let snippets = get_by_tag(&client, &cli.server, &tag).await?;
            if snippets.is_empty() {
                println!("No snippets found with tag '{}'", tag);
            } else {
                print_snippets(&snippets);
            }
        }
        
        Commands::List => {
            let snippets = match fetch_snippets(&client, &cli.server).await {
                Ok(s) => {
                    cache_snippets(&s)?;
                    s
                }
                Err(e) => {
                    println!("Warning: Failed to fetch from server: {}. Using cache.", e);
                    load_cache().unwrap_or_default()
                }
            };
            
            if snippets.is_empty() {
                println!("No snippets found");
            } else {
                print_snippets(&snippets);
            }
        }
        
        Commands::Get { id } => {
            match get_snippet(&client, &cli.server, id).await {
                Ok(snippet) => print_snippets(&[snippet]),
                Err(e) => {
                    println!("Warning: {}. Trying cache.", e);
                    if let Some(cached) = load_cache() {
                        if let Some(snippet) = cached.iter().find(|s| s.id == id) {
                            print_snippets(&[snippet.clone()]);
                            return Ok(());
                        }
                    }
                    println!("Snippet not found");
                }
            }
        }
        
        Commands::Delete { id } => {
            delete_snippet(&client, &cli.server, id).await?;
            println!("Snippet deleted successfully!");
            
            let all_snippets = fetch_snippets(&client, &cli.server).await?;
            cache_snippets(&all_snippets)?;
        }
    }
    
    Ok(())
}
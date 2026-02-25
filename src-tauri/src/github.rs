use git2::{Repository, Branch, BranchType, Oid};
use reqwest;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct GitHubRepo {
    pub name: String,
    pub description: String,
    pub private: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GitHubToken {
    pub token: String,
}

pub async fn create_github_repo(
    token: &str,
    repo: &GitHubRepo,
) -> Result<String, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let url = "https://api.github.com/user/repos";
    
    let response = client
        .post(url)
        .header("Authorization", format!("token {}", token))
        .header("Accept", "application/vnd.github.v3+json")
        .json(&repo)
        .send()
        .await?;
    
    let repo_data: serde_json::Value = response.json().await?;
    let clone_url = repo_data["clone_url"].as_str().unwrap_or("");
    
    Ok(clone_url.to_string())
}

pub fn init_git_repo(path: &str) -> Result<Repository, git2::Error> {
    let repo = Repository::init(path)?;
    Ok(repo)
}

pub fn commit_and_push(
    repo: &Repository,
    branch_name: &str,
    commit_message: &str,
    remote_name: &str,
) -> Result<(), git2::Error> {
    // Add all files
    let mut index = repo.index()?;
    index.add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)?;
    index.write_tree()?;
    
    // Create commit
    let tree_id = index.write_tree()?;
    let tree = repo.find_tree(tree_id)?;
    
    let signature = repo.signature()?;
    let parent = repo.head()?.peel_to_commit()?;
    
    let commit_id = repo.commit(
        Some("HEAD"),
        &signature,
        &signature,
        commit_message,
        &tree,
        &[&parent],
    )?;
    
    // Push to remote
    let mut remote = repo.find_remote(remote_name)?;
    let mut callbacks = git2::RemoteCallbacks::new();
    callbacks.credentials(|_url, username_from_url, _allowed_types| {
        git2::Cred::user_ssh_key_from_agent(username_from_url.unwrap_or("git"))
    });
    
    let mut push_options = git2::PushOptions::new();
    push_options.remote_callbacks(callbacks);
    
    remote.push(&[&format!("refs/heads/{}:refs/heads/{}", branch_name, branch_name)], Some(&mut push_options))?;
    
    Ok(())
}

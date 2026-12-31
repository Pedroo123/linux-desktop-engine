//! Public GitHub data for the tray slot. No login and no token: only the
//! username the user typed is sent, and responses are cached on disk.

use std::{
    fs,
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    error::{Error, Result, msg},
    paths::{APP, Dirs},
};

pub const REFRESH: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Repo {
    pub name: String,
    pub url: String,
    pub description: String,
    pub stars: u64,
    #[serde(default)]
    pub language: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub login: String,
    pub name: Option<String>,
    pub url: String,
    pub avatar_url: String,
    pub repos: Vec<Repo>,
    pub activity: Vec<String>,
    pub fetched_at: u64,
    #[serde(default)]
    pub followers: u64,
    #[serde(default)]
    pub public_repos: u64,
}

pub fn valid_username(name: &str) -> bool {
    (1..=39).contains(&name.len())
        && !name.starts_with('-')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn cache_file(dirs: &Dirs, user: &str) -> PathBuf {
    dirs.cache.join(APP).join(format!("github-{}.json", user.to_ascii_lowercase()))
}

pub fn cached(dirs: &Dirs, user: &str) -> Option<Profile> {
    if !valid_username(user) {
        return None;
    }
    serde_json::from_slice(&fs::read(cache_file(dirs, user)).ok()?).ok()
}

/// Returns the profile, from cache while it is fresh. If GitHub cannot be
/// reached, a stale copy is better than nothing. Blocks: call off the UI thread.
pub fn load(dirs: &Dirs, user: &str) -> Result<Profile> {
    if !valid_username(user) {
        return Err(Error::Message(format!("not a GitHub username: {user:?}")));
    }
    let old = cached(dirs, user);
    if let Some(profile) = &old
        && now().saturating_sub(profile.fetched_at) < REFRESH.as_secs()
    {
        return Ok(profile.clone());
    }
    match fetch(user) {
        Ok(profile) => {
            let path = cache_file(dirs, user);
            fs::create_dir_all(dirs.cache.join(APP))?;
            fs::write(path, serde_json::to_vec(&profile).map_err(msg)?)?;
            Ok(profile)
        }
        Err(error) => old.ok_or(error),
    }
}

fn get(url: &str) -> Result<Vec<u8>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .https_only(true)
        .build()
        .into();
    agent
        .get(url)
        .header("User-Agent", APP)
        .call()
        .map_err(msg)?
        .body_mut()
        .with_config()
        .limit(4 * 1024 * 1024)
        .read_to_vec()
        .map_err(msg)
}

fn json(url: &str) -> Result<Value> {
    serde_json::from_slice(&get(url)?).map_err(msg)
}

fn fetch(user: &str) -> Result<Profile> {
    let api = format!("https://api.github.com/users/{user}");
    let profile = json(&api)?;
    let repos = json(&format!("{api}/repos?sort=pushed&per_page=5"))?;
    let events = json(&format!("{api}/events/public?per_page=10"))?;
    parse(&profile, &repos, &events)
}

pub fn parse(profile: &Value, repos: &Value, events: &Value) -> Result<Profile> {
    let text = |value: &Value, key: &str| value[key].as_str().unwrap_or_default().to_owned();
    let login = text(profile, "login");
    if !valid_username(&login) {
        return Err(msg("unexpected answer from GitHub"));
    }
    let repos = repos
        .as_array()
        .into_iter()
        .flatten()
        .map(|repo| Repo {
            name: text(repo, "name"),
            url: text(repo, "html_url"),
            description: text(repo, "description"),
            stars: repo["stargazers_count"].as_u64().unwrap_or(0),
            language: text(repo, "language"),
        })
        .filter(|repo| is_github_page(&repo.url))
        .collect();
    let activity = events.as_array().into_iter().flatten().filter_map(describe).collect();
    Ok(Profile {
        url: format!("https://github.com/{login}"),
        name: profile["name"].as_str().map(str::to_owned),
        avatar_url: text(profile, "avatar_url"),
        login,
        repos,
        activity,
        fetched_at: now(),
        followers: profile["followers"].as_u64().unwrap_or(0),
        public_repos: profile["public_repos"].as_u64().unwrap_or(0),
    })
}

fn describe(event: &Value) -> Option<String> {
    let repo = event["repo"]["name"].as_str()?;
    let action = match event["type"].as_str()? {
        "PushEvent" => "Pushed to",
        "PullRequestEvent" => "Pull request in",
        "IssuesEvent" => "Issue in",
        "IssueCommentEvent" => "Commented in",
        "CreateEvent" => "Created something in",
        "ForkEvent" => "Forked",
        "WatchEvent" => "Starred",
        "ReleaseEvent" => "Released in",
        _ => return None,
    };
    Some(format!("{action} {repo}"))
}

/// Only links on github.com are ever opened.
pub fn is_github_page(url: &str) -> bool {
    url.starts_with("https://github.com/")
}

pub fn avatar(profile: &Profile) -> Result<Vec<u8>> {
    if !profile.avatar_url.starts_with("https://avatars.githubusercontent.com/") {
        return Err(msg("unexpected avatar address"));
    }
    get(&profile.avatar_url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_usernames() {
        assert!(valid_username("octo-cat1"));
        for bad in ["", "-a", "a/b", "a?x=1", &"a".repeat(40)] {
            assert!(!valid_username(bad), "{bad}");
        }
    }

    #[test]
    fn parses_and_drops_foreign_links() {
        let profile = parse(
            &json!({"login": "octocat", "name": null, "avatar_url": "https://x"}),
            &json!([
                {"name": "a", "html_url": "https://github.com/octocat/a", "stargazers_count": 2},
                {"name": "b", "html_url": "https://evil.example/b"}
            ]),
            &json!([{"type": "PushEvent", "repo": {"name": "octocat/a"}}, {"type": "Other", "repo": {"name": "x"}}]),
        )
        .unwrap();
        assert_eq!(profile.repos.len(), 1);
        assert_eq!(profile.activity, ["Pushed to octocat/a"]);
        assert!(avatar(&profile).is_err());
    }
}

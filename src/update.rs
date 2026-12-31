use std::time::Duration;

// the release feed on Codeberg; the release workflow publishes the builds there
const LATEST_API: &str = "https://codeberg.org/api/v1/repos/AstroJr0/wauther/releases/latest";
pub const RELEASE_URL: &str = "https://codeberg.org/AstroJr0/wauther/releases/latest";

pub struct Update {
    pub tag: String,
}

// returns the latest release when it is newer than this build, or None when offline, rate limited or up to date
pub fn check() -> Option<Update> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout(Duration::from_secs(8))
        .user_agent(concat!("wauther/", env!("CARGO_PKG_VERSION")))
        .build();
    let body = agent.get(LATEST_API).call().ok()?.into_string().ok()?;
    let json: serde_json::Value = serde_json::from_str(&body).ok()?;
    let tag = json.get("tag_name")?.as_str()?.trim().to_owned();
    newer(&tag, env!("CARGO_PKG_VERSION")).then_some(Update { tag })
}

// true when `tag` is a higher version than `current`; both look like v2.3.0 or 2.3.0
pub fn newer(tag: &str, current: &str) -> bool {
    version(tag) > version(current)
}

// major, minor and patch as one number so a plain compare works
fn version(text: &str) -> u64 {
    let mut parts = text
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(['.', '-', '+'])
        .map(|part| part.parse::<u64>().unwrap_or(0));
    parts.next().unwrap_or(0) * 1_000_000
        + parts.next().unwrap_or(0) * 1_000
        + parts.next().unwrap_or(0)
}

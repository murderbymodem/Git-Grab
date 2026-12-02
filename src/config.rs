//! Configuration file (TOML) format and validation.

use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};


// `deny_unknown_fields` doesn't work together with `flatten`, so unknown keys
// are caught by `check_unknown_keys` instead.
#[derive(Debug, Deserialize)]
pub struct Config {
    /// Root folder of the archive: a mounted path or a UNC path (\\server\share\dir).
    pub archive_root: PathBuf,
    /// Extra folders that get a copy of the archive (e.g. a network share).
    #[serde(default)]
    pub mirrors: Vec<PathBuf>,
    /// GitHub token. If unset: GITHUB_TOKEN / GH_TOKEN, then the token saved by `login`.
    #[serde(default)]
    pub github_token: Option<String>,
    /// API base URL; change it for GitHub Enterprise Server.
    #[serde(default = "default_api_url")]
    pub api_url: String,
    /// Client ID of a GitHub OAuth App with device flow enabled, for `login`.
    #[serde(default)]
    pub oauth_client_id: Option<String>,
    /// Minutes between checks in `watch` mode.
    #[serde(default = "default_interval")]
    pub interval_minutes: u64,
    #[serde(flatten)]
    pub defaults: RepoOptions,
    /// Also archive the repos starred by a GitHub account.
    #[serde(default)]
    pub starred: Option<StarredConfig>,
    /// Also archive the projects starred by a GitLab account (gitlab.com or self-hosted).
    #[serde(default)]
    pub gitlab_starred: Option<StarredConfig>,
    /// A plain list of project links, kept at the bottom of the config.
    #[serde(default)]
    pub projects: Option<ProjectsConfig>,
    #[serde(default, rename = "repo")]
    pub repos: Vec<RepoConfig>,
    /// Users or organizations whose repos are all archived (any site).
    #[serde(default, rename = "account")]
    pub accounts: Vec<AccountConfig>,
    /// Settings for sites other than github.com: kind and login token.
    #[serde(default, rename = "site")]
    pub sites: Vec<SiteConfig>,
}

#[derive(Debug, Deserialize)]
pub struct AccountConfig {
    /// The account's page, e.g. "https://git.magicbean.dev/MagicBeanDev", or
    /// "host/name", or just "name" for a GitHub account.
    pub url: String,
    #[serde(default)]
    pub ignore: Vec<String>,
    #[serde(default = "yes")]
    pub include_forks: bool,
    #[serde(default = "yes")]
    pub include_archived: bool,
    #[serde(flatten)]
    pub options: RepoOptions,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteConfig {
    /// "https://git.example.dev" or just the host.
    pub url: String,
    /// "github", "gitlab", "gitea" or "forgejo". Detected if left out.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// Token for this site (or use `login --site`).
    pub token: Option<String>,
    /// Name of this site's folder in the archive (default: its host name).
    pub folder: Option<String>,
}

/// Options that can be set globally and overridden per repo (or for starred repos).
#[derive(Debug, Default, Deserialize, Clone)]
pub struct RepoOptions {
    /// How many of the newest releases to archive.
    pub releases: Option<usize>,
    pub include_prereleases: Option<bool>,
    /// When prereleases are off and a project has only prereleases (e.g. just
    /// nightlies), archive its newest prereleases instead of nothing.
    pub prereleases_if_no_release: Option<bool>,
    /// For a project with no releases at all, archive a zip of its code
    /// (default branch) instead, re-taken when the code changes.
    pub snapshot_if_no_release: Option<bool>,
    /// Also archive the site's auto-generated source zip.
    pub include_source: Option<bool>,
    /// Delete archived releases older than the newest N (only ones this tool downloaded).
    pub keep_versions: Option<usize>,
    /// Only download assets matching one of these wildcard patterns (empty = all).
    #[serde(default)]
    pub include: Vec<String>,
    /// Skip assets matching any of these wildcard patterns.
    #[serde(default)]
    pub exclude: Vec<String>,
    /// Keep a copy of the repo's README in the project folder.
    pub save_readme: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectsConfig {
    /// Links to projects on any supported site, or owner/name for GitHub.
    #[serde(default)]
    pub links: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RepoConfig {
    /// "owner/name"
    pub repo: String,
    /// Project folder name; defaults to the repo name.
    pub folder: Option<String>,
    #[serde(flatten)]
    pub options: RepoOptions,
}

#[derive(Debug, Deserialize)]
pub struct StarredConfig {
    #[serde(default = "yes")]
    pub enabled: bool,
    /// [gitlab_starred] only: the GitLab site (default https://gitlab.com).
    pub url: Option<String>,
    /// Whose stars to use. Unset = the logged-in account (needs a token).
    pub user: Option<String>,
    /// Starred repos to skip, as owner/name wildcards (e.g. "someorg/*").
    #[serde(default)]
    pub ignore: Vec<String>,
    #[serde(default = "yes")]
    pub include_forks: bool,
    #[serde(default = "yes")]
    pub include_archived: bool,
    /// Delete a starred project's archived files once it's unstarred.
    #[serde(default)]
    pub remove_unstarred: bool,
    /// Options for starred repos, overriding the global ones.
    #[serde(flatten)]
    pub options: RepoOptions,
}

/// The settings for one repo after merging the option layers.
#[derive(Debug, Clone)]
pub struct Effective {
    pub releases: usize,
    pub include_prereleases: bool,
    pub prereleases_if_no_release: bool,
    pub snapshot_if_no_release: bool,
    pub include_source: bool,
    pub keep_versions: Option<usize>,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub save_readme: bool,
}

pub const DEFAULT_GITLAB: &str = "https://gitlab.com";

fn default_api_url() -> String {
    "https://api.github.com".into()
}
fn default_interval() -> u64 {
    360
}
fn yes() -> bool {
    true
}

const OPTION_KEYS: &[&str] =
    &["releases", "include_prereleases", "prereleases_if_no_release", "snapshot_if_no_release", "include_source", "keep_versions", "include", "exclude", "save_readme"];
const TOP_KEYS: &[&str] = &[
    "archive_root", "mirrors", "github_token", "api_url", "oauth_client_id", "interval_minutes", "starred", "gitlab_starred", "repo", "account", "site", "projects",
];
const REPO_KEYS: &[&str] = &["repo", "folder"];
const STARRED_KEYS: &[&str] = &["enabled", "user", "ignore", "include_forks", "include_archived", "remove_unstarred"];
const GITLAB_STARRED_KEYS: &[&str] = &["enabled", "url", "user", "ignore", "include_forks", "include_archived", "remove_unstarred"];
const ACCOUNT_KEYS: &[&str] = &["url", "ignore", "include_forks", "include_archived"];

/// Rejects misspelled keys, which serde would otherwise silently ignore.
fn check_unknown_keys(text: &str) -> Result<()> {
    let table: toml::Table = toml::from_str(text)?;
    let known = |k: &str, extra: &[&str]| OPTION_KEYS.contains(&k) || extra.contains(&k);
    for k in table.keys() {
        if !known(k, TOP_KEYS) {
            bail!("unknown setting \"{k}\" in config");
        }
    }
    if let Some(toml::Value::Table(s)) = table.get("gitlab_starred") {
        for k in s.keys() {
            if !known(k, GITLAB_STARRED_KEYS) {
                bail!("unknown setting \"{k}\" in [gitlab_starred]");
            }
        }
    }
    if let Some(toml::Value::Table(s)) = table.get("starred") {
        for k in s.keys() {
            if !known(k, STARRED_KEYS) {
                bail!("unknown setting \"{k}\" in [starred]");
            }
        }
    }
    if let Some(toml::Value::Array(accounts)) = table.get("account") {
        for a in accounts.iter().filter_map(|a| a.as_table()) {
            let name = a.get("url").and_then(|v| v.as_str()).unwrap_or("?");
            for k in a.keys() {
                if !known(k, ACCOUNT_KEYS) {
                    bail!("unknown setting \"{k}\" in [[account]] {name}");
                }
            }
        }
    }
    if let Some(toml::Value::Array(repos)) = table.get("repo") {
        for r in repos.iter().filter_map(|r| r.as_table()) {
            let name = r.get("repo").and_then(|v| v.as_str()).unwrap_or("?");
            for k in r.keys() {
                if !known(k, REPO_KEYS) {
                    bail!("unknown setting \"{k}\" in [[repo]] {name}");
                }
            }
        }
    }
    Ok(())
}

pub fn example() -> &'static str {
    include_str!("../config.example.toml")
}

impl Config {
    pub fn load(path: &Path) -> Result<Config> {
        let text = std::fs::read_to_string(path).with_context(|| {
            format!("cannot read config file {} (create one with the `init` command)", path.display())
        })?;
        Self::parse(&text).with_context(|| format!("invalid config file {}", path.display()))
    }

    pub fn parse(text: &str) -> Result<Config> {
        let cfg: Config = toml::from_str(text)?;
        check_unknown_keys(text)?;
        cfg.validate()?;
        Ok(cfg)
    }

    fn validate(&self) -> Result<()> {
        if self.archive_root.as_os_str().is_empty() {
            bail!("archive_root must not be empty");
        }
        let norm = |p: &Path| p.to_string_lossy().trim_end_matches(['/', '\\']).to_lowercase();
        let root = norm(&self.archive_root);
        let mut seen = std::collections::HashSet::new();
        for m in &self.mirrors {
            let mn = norm(m);
            if mn.is_empty() {
                bail!("mirrors must not contain an empty path");
            }
            if mn == root {
                bail!("mirror {} is the same folder as archive_root", m.display());
            }
            if !seen.insert(mn) {
                bail!("mirror {} is listed twice", m.display());
            }
        }
        if self.interval_minutes == 0 {
            bail!("interval_minutes must be at least 1");
        }
        let check_counts = |what: &str, o: &RepoOptions| -> Result<()> {
            for (key, v) in [
                ("releases", o.releases.or(self.defaults.releases)),
                ("keep_versions", o.keep_versions.or(self.defaults.keep_versions)),
            ] {
                if v == Some(0) {
                    bail!("{key} for {what} must be at least 1");
                }
            }
            Ok(())
        };
        check_counts("the defaults", &self.defaults)?;
        if let Some(s) = &self.starred {
            check_counts("[starred]", &s.options)?;
        }
        if let Some(s) = &self.gitlab_starred {
            check_counts("[gitlab_starred]", &s.options)?;
            let url = s.url.as_deref().unwrap_or(DEFAULT_GITLAB);
            crate::forge::Location::parse(&format!("{}/x", url.trim_end_matches('/')), 1)
                .with_context(|| format!("[gitlab_starred] url {url}"))?;
        }
        let mut folders = std::collections::HashSet::new();
        for r in &self.all_repos() {
            crate::forge::Location::parse(&r.repo, 2).with_context(|| format!("[[repo]] {}", r.repo))?;
            check_counts(&r.repo, &r.options)?;
            let source = crate::forge::Location::parse(&r.repo, 2).map(|l| self.source_folder(&l.host)).unwrap_or_default();
            let folder = format!("{source}/{}", self.project_folder(r)).to_lowercase();
            if !folders.insert(folder.clone()) {
                bail!("two repos use the project folder \"{folder}\"; set `folder` on one of them");
            }
        }
        for a in &self.accounts {
            crate::forge::Location::parse(&a.url, 1).with_context(|| format!("[[account]] {}", a.url))?;
            check_counts(&a.url, &a.options)?;
        }
        for site in &self.sites {
            crate::forge::Location::parse(&format!("{}/x", site.url.trim_end_matches('/')), 1)
                .with_context(|| format!("[[site]] {}", site.url))?;
            if let Some(k) = &site.kind {
                if crate::forge::Kind::parse(k).is_none() {
                    bail!("[[site]] {}: type must be \"github\", \"gitlab\", \"gitea\" or \"forgejo\"", site.url);
                }
            }
        }
        Ok(())
    }

    pub fn starred_enabled(&self) -> Option<&StarredConfig> {
        self.starred.as_ref().filter(|s| s.enabled)
    }

    pub fn gitlab_starred_enabled(&self) -> Option<&StarredConfig> {
        self.gitlab_starred.as_ref().filter(|s| s.enabled)
    }

    /// Every individually listed project: [[repo]] entries, then [projects] links.
    pub fn all_repos(&self) -> Vec<RepoConfig> {
        let links = self.projects.iter().flat_map(|p| &p.links).filter(|l| !l.trim().is_empty());
        self.repos
            .iter()
            .cloned()
            .chain(links.map(|l| RepoConfig { repo: l.trim().to_string(), folder: None, options: RepoOptions::default() }))
            .collect()
    }

    pub fn project_folder(&self, r: &RepoConfig) -> String {
        let name = r.folder.clone().unwrap_or_else(|| match crate::forge::Location::parse(&r.repo, 2) {
            Ok(l) => l.name().to_string(),
            Err(_) => r.repo.clone(),
        });
        crate::util::sanitize(&name)
    }

    /// The folder a site's projects go in: <archive_root>/<this>/<Project>/.
    pub fn source_folder(&self, host: &str) -> String {
        if let Some(f) = self.site(host).and_then(|s| s.folder.as_deref()).filter(|f| !f.trim().is_empty()) {
            return crate::util::sanitize(f.trim());
        }
        crate::util::sanitize(match host {
            "github.com" => "GitHub",
            "gitlab.com" => "GitLab",
            "codeberg.org" => "Codeberg",
            other => other,
        })
    }

    /// The [[site]] entry for a host, if any.
    pub fn site(&self, host: &str) -> Option<&SiteConfig> {
        self.sites.iter().find(|s| {
            crate::forge::Location::parse(&format!("{}/x", s.url.trim_end_matches('/')), 1).is_ok_and(|l| l.host == host)
        })
    }

    /// Merges `layer` (per-repo or [starred] options) over the global defaults.
    pub fn effective(&self, layer: &RepoOptions) -> Effective {
        let d = &self.defaults;
        let o = layer;
        let pick = |a: &Vec<String>, b: &Vec<String>| if a.is_empty() { b.clone() } else { a.clone() };
        let mut exclude = d.exclude.clone();
        exclude.extend(o.exclude.iter().cloned());
        Effective {
            releases: o.releases.or(d.releases).unwrap_or(1),
            include_prereleases: o.include_prereleases.or(d.include_prereleases).unwrap_or(false),
            prereleases_if_no_release: o.prereleases_if_no_release.or(d.prereleases_if_no_release).unwrap_or(true),
            snapshot_if_no_release: o.snapshot_if_no_release.or(d.snapshot_if_no_release).unwrap_or(false),
            include_source: o.include_source.or(d.include_source).unwrap_or(false),
            keep_versions: o.keep_versions.or(d.keep_versions),
            include: pick(&o.include, &d.include),
            exclude,
            save_readme: o.save_readme.or(d.save_readme).unwrap_or(true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_example_config() {
        let cfg = Config::parse(example()).unwrap();
        assert_eq!(cfg.all_repos().len(), 1); // the one active link
        assert!(cfg.starred.is_some() && cfg.gitlab_starred.is_some());
    }

    #[test]
    fn per_repo_overrides_global() {
        let cfg = Config::parse(
            r#"
            archive_root = "/tmp/x"
            releases = 3
            exclude = ["*.sig"]
            [starred]
            releases = 1
            ignore = ["big/*"]
            [[repo]]
            repo = "a/b"
            releases = 5
            exclude = ["*.txt"]
            [[repo]]
            repo = "c/d"
            folder = "Dee"
            "#,
        )
        .unwrap();
        let a = cfg.effective(&cfg.repos[0].options);
        assert_eq!(a.releases, 5);
        assert_eq!(a.exclude, vec!["*.sig", "*.txt"]);
        assert_eq!(cfg.effective(&cfg.repos[1].options).releases, 3);
        let s = cfg.starred_enabled().unwrap();
        assert_eq!(cfg.effective(&s.options).releases, 1);
        assert_eq!(s.ignore, ["big/*"]);
        assert_eq!(cfg.project_folder(&cfg.repos[0]), "b");
        assert_eq!(cfg.project_folder(&cfg.repos[1]), "Dee");
    }

    #[test]
    fn mirrors() {
        let cfg = Config::parse("archive_root = 'D:\\Archive'\nmirrors = ['\\\\nas\\software']").unwrap();
        assert_eq!(cfg.mirrors, [PathBuf::from(r"\\nas\software")]);
        assert!(Config::parse("archive_root = '/a'\nmirrors = ['/a/']").is_err());
        assert!(Config::parse("archive_root = '/a'\nmirrors = ['/b', '/B']").is_err());
    }

    #[test]
    fn project_links_and_gitlab_stars() {
        let cfg = Config::parse(
            "archive_root = '/a'\n[gitlab_starred]\nurl = 'https://gitlab.example.org'\nremove_unstarred = true\n\
             [[repo]]\nrepo = 'a/tool'\nreleases = 3\n\
             [projects]\nlinks = ['https://gitlab.com/g/p', 'b/other', '  ']",
        )
        .unwrap();
        let all = cfg.all_repos();
        assert_eq!(all.iter().map(|r| r.repo.as_str()).collect::<Vec<_>>(), ["a/tool", "https://gitlab.com/g/p", "b/other"]);
        assert_eq!(cfg.effective(&all[0].options).releases, 3);
        assert_eq!(cfg.project_folder(&all[1]), "p");
        assert!(cfg.gitlab_starred_enabled().unwrap().remove_unstarred);
        // url belongs to [gitlab_starred] only; links are checked like [[repo]].
        assert!(Config::parse("archive_root = '/a'\n[starred]\nurl = 'x'").is_err());
        assert!(Config::parse("archive_root = '/a'\n[projects]\nlinks = ['nope']").is_err());
        assert!(Config::parse("archive_root = '/a'\n[projects]\nlinks = ['a/x', 'b/x']").is_err()); // same folder
    }

    #[test]
    fn source_folders() {
        let cfg = Config::parse(
            "archive_root = '/a'\n[[site]]\nurl = 'https://git.magicbean.dev'\nfolder = 'MagicBean'\n\
             [[repo]]\nrepo = 'a/tool'\n[[repo]]\nrepo = 'https://git.magicbean.dev/x/tool'",
        )
        .unwrap();
        assert_eq!(cfg.source_folder("github.com"), "GitHub");
        assert_eq!(cfg.source_folder("gitlab.com"), "GitLab");
        assert_eq!(cfg.source_folder("git.magicbean.dev"), "MagicBean");
        assert_eq!(cfg.source_folder("git.example.org:3000"), "git.example.org_3000");
        // Same project name on two sites is fine; twice on one site isn't.
        assert!(Config::parse("archive_root = '/a'\n[[repo]]\nrepo = 'a/tool'\n[[repo]]\nrepo = 'b/tool'").is_err());
    }

    #[test]
    fn rejects_typos_and_bad_values() {
        assert!(Config::parse("archive_root = \"/x\"\nrelease = 2").is_err());
        assert!(Config::parse("archive_root = \"/x\"\n[starred]\nusr = \"me\"").is_err());
        assert!(Config::parse("archive_root = \"/x\"\n[[repo]]\nrepo = \"a/b\"\nfolders = \"x\"").is_err());
        assert!(Config::parse("archive_root = \"/x\"\n[[repo]]\nrepo = \"nope\"").is_err());
        assert!(Config::parse("archive_root = \"/x\"\n[starred]\nkeep_versions = 0").is_err());
    }
}

// Stamps the short commit into the binary so the shell can show it in the
// bottom-left corner next to the version, like the web app's build-time
// __COMMIT_HASH__.
fn main() {
    let git = |args: &[&str]| -> Option<String> {
        let out = std::process::Command::new("git").args(args).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    // HEAD only names the branch: a commit changes the branch's ref, not
    // HEAD, so watch the ref itself (and packed-refs, where git may move it).
    for path in ["HEAD", "packed-refs"] {
        if let Some(p) = git(&["rev-parse", "--git-path", path]) {
            println!("cargo:rerun-if-changed={p}");
        }
    }
    if let Some(r) = git(&["symbolic-ref", "-q", "HEAD"]).and_then(|r| git(&["rev-parse", "--git-path", &r])) {
        println!("cargo:rerun-if-changed={r}");
    }
    if let Some(sha) = git(&["rev-parse", "--short=6", "HEAD"]).filter(|s| !s.is_empty()) {
        println!("cargo:rustc-env=GRAVIZ_COMMIT={sha}");
    }
}

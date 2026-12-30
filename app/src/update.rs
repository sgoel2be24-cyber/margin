//! Updates from Margin's releases on GitHub. The download must carry the same signature as the copy that is running, so
//! nobody but its maker can ship one. macOS goes by that signature too: it is why Accessibility access survives.
use crate::sys;
use margin_core::version::newer;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

const NOW: &str = env!("CARGO_PKG_VERSION");
/// Set MARGIN_FEED while building to try updates from a server of your own, on 127.0.0.1. Releases are built without it.
const FEED: &str = match option_env!("MARGIN_FEED") { Some(f) => f, None => "https://api.github.com/repos/sgoel2be24-cyber/margin/releases/latest" };
const FROM: &str = match option_env!("MARGIN_FEED") { Some(_) => "http://127.0.0.1:", None => "https://github.com/sgoel2be24-cyber/margin/releases/download/" };
const PROTO: &str = match option_env!("MARGIN_FEED") { Some(_) => "=http", None => "=https" };
const PAGE: &str = "https://github.com/sgoel2be24-cyber/margin/releases/latest";

#[derive(Clone, PartialEq)]
enum Phase { Idle, Checking, Current, Offline, Ready { version: String, zip: String }, Installing { version: String }, Failed { version: String, why: String } }
static PHASE: Mutex<Phase> = Mutex::new(Phase::Idle);

fn phase() -> Phase { PHASE.lock().unwrap().clone() }
fn enter(p: Phase) {
    *PHASE.lock().unwrap() = p;
    sys::ask_main(crate::mac::refresh_panel);
}

/// For the panel.
pub fn state() -> Value {
    match phase() {
        Phase::Idle => json!({"phase": "idle"}),
        Phase::Checking => json!({"phase": "checking"}),
        Phase::Current => json!({"phase": "current"}),
        Phase::Offline => json!({"phase": "offline"}),
        Phase::Ready { version, .. } => json!({"phase": "ready", "version": version}),
        Phase::Installing { version } => json!({"phase": "installing", "version": version}),
        Phase::Failed { version, why } => json!({"phase": "failed", "version": version, "why": why}),
    }
}

/// Look for a newer release. The daily look keeps quiet when it finds nothing.
pub fn check(asked: bool) {
    {
        let mut p = PHASE.lock().unwrap();
        if matches!(*p, Phase::Checking | Phase::Installing { .. }) { return; }
        if !asked && matches!(*p, Phase::Ready { .. } | Phase::Failed { .. }) { return; }
        *p = Phase::Checking;
    }
    std::thread::spawn(move || {
        let quiet = |p| if asked { p } else { Phase::Idle };
        enter(match latest() {
            Err(()) => quiet(Phase::Offline),
            Ok(None) => quiet(Phase::Current),
            Ok(Some((version, zip))) => Phase::Ready { version, zip },
        });
        // With a server of your own there is nobody to press the button.
        if option_env!("MARGIN_FEED").is_some() { install(); }
    });
}

fn latest() -> Result<Option<(String, String)>, ()> {
    let out = Command::new("/usr/bin/curl")
        .args(["-sSL", "--proto", PROTO, "--max-time", "20", "-H", "Accept: application/vnd.github+json", "-w", "\n%{http_code}", FEED])
        .stderr(Stdio::null()).output().map_err(|_| ())?;
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, code) = text.rsplit_once('\n').ok_or(())?;
    match code { "200" => {} "404" => return Ok(None), _ => return Err(()) } // 404: nothing released yet
    let v: Value = serde_json::from_str(body).map_err(|_| ())?;
    let tag = v["tag_name"].as_str().ok_or(())?;
    if !newer(tag, NOW) { return Ok(None); }
    let zip = v["assets"].as_array().into_iter().flatten().filter(|a| a["name"] == "Margin.zip")
        .find_map(|a| a["browser_download_url"].as_str()).filter(|u| u.starts_with(FROM));
    Ok(zip.map(|z| (tag.trim_start_matches('v').to_string(), z.to_string())))
}

/// Download, check and put in place, then start the new one.
pub fn install() {
    let (version, zip) = {
        let mut p = PHASE.lock().unwrap();
        let Phase::Ready { version, zip } = p.clone() else { return };
        *p = Phase::Installing { version: version.clone() };
        (version, zip)
    };
    std::thread::spawn(move || {
        sys::ask_main(crate::mac::refresh_panel);
        let work = std::env::temp_dir().join(format!("margin-update-{}", std::process::id()));
        let done = replace(&work, &version, &zip);
        let _ = std::fs::remove_dir_all(&work);
        match done {
            Ok(app) => crate::mac::restart(app),
            Err(why) => { eprintln!("Update to {version}: {why}"); enter(Phase::Failed { version, why: why.into() }) }
        }
    });
}

pub fn open_page() { let _ = Command::new("/usr/bin/open").arg(PAGE).status(); }

fn ran(c: &mut Command) -> bool { c.stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success()) }

/// What macOS knows this copy by. None if that is only this exact build, as when it was signed without a certificate.
fn signature(app: &Path) -> Option<String> {
    let out = Command::new("/usr/bin/codesign").args(["-d", "-r-"]).arg(app).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let rule = text.lines().find_map(|l| l.split_once("designated => "))?.1.trim().to_string();
    (!rule.is_empty() && !rule.contains("cdhash")).then_some(rule)
}

fn replace(work: &Path, version: &str, zip: &str) -> Result<PathBuf, &'static str> {
    let app = crate::mac::bundle().ok_or("Margin is not running as an app.")?;
    let rule = signature(&app).ok_or("This copy cannot update itself.")?;
    let _ = std::fs::remove_dir_all(work);
    std::fs::create_dir(work).map_err(|_| "There is no room to download it.")?;
    let file = work.join("Margin.zip");
    if !ran(Command::new("/usr/bin/curl").args(["-fsSL", "--proto", PROTO, "--max-time", "300", "--max-filesize", "100000000", "-o"]).arg(&file).arg(zip)) {
        return Err("The download did not finish.");
    }
    if !ran(Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(&file).arg(work)) { return Err("The download is damaged."); }
    let new = work.join("Margin.app");
    if !ran(Command::new("/usr/bin/codesign").args(["--verify", "--deep", "--strict", "-R"]).arg(format!("={rule}")).arg(&new)) {
        return Err("The download is not signed by Margin's maker.");
    }
    // An old release under a new name would bring old faults back.
    let says = Command::new("/usr/bin/plutil").args(["-extract", "CFBundleShortVersionString", "raw", "-o", "-"]).arg(new.join("Contents/Info.plist")).output();
    if !says.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == version) { return Err("The download is another version."); }
    // Inside the app, because many people may change Margin but not add to Applications. The swap is a single step, so
    // there is a whole Margin there at every moment.
    let (old, next) = (app.join("Contents"), app.join("Contents.new"));
    let _ = std::fs::remove_dir_all(&next);
    let placed = ran(Command::new("/usr/bin/ditto").arg(new.join("Contents")).arg(&next)) && sys::swap(&old, &next);
    let _ = std::fs::remove_dir_all(&next);
    if placed { Ok(app) } else { Err("Margin may not change itself where it is.") }
}

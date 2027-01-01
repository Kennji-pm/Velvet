//! Updating. The new version is fetched, checked and tried before anything is replaced. The old file
//! stays next to it, and that old program watches over the first seconds of the new one: if it does not
//! start, everything goes back to how it was.
use crate::jobs::{Link, Msg};
use crate::{guard, win};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use velvet_core::i18n::tr;
use velvet_core::release::{self, Memory, Release, LARGEST, LARGEST_SETUP, LATEST_API};
use velvet_core::store;
use velvet_platform::util::{sha256, thread};
use velvet_platform::web;
use windows::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS};

/// What came of looking for a new version.
pub enum Answer {
    Newest(Release),
    /// There is no release, or none this program could use.
    Nothing,
    Silence,
}

/// What is remembered between two runs.
pub fn memory_file() -> PathBuf {
    crate::app::file("update.json")
}
fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
/// The files next to the program that updating needs: the one to come and the one before.
fn new(exe: &Path) -> PathBuf {
    exe.with_extension("new.exe")
}
fn old(exe: &Path) -> PathBuf {
    exe.with_extension("old.exe")
}
/// Once nobody needs them any more.
pub fn clean() {
    clean_beside(&exe());
}
pub fn clean_beside(exe: &Path) {
    for f in [new(exe), old(exe)] {
        let _ = std::fs::remove_file(f);
    }
}

pub fn look(link: &Link) {
    let link = link.clone();
    thread("update", move || {
        link.send(Msg::Release(match web::get(LATEST_API) {
            Ok(t) => release::read(&t).map_or(Answer::Nothing, Answer::Newest),
            Err(e) if web::missing(&e) => Answer::Nothing,
            Err(_) => Answer::Silence,
        }));
    });
}

/// Fetch it and put it in place. When that has worked, this program only has to end.
pub fn fetch(link: &Link, r: Release, trial: bool) {
    let link = link.clone();
    thread("update", move || {
        let done =
            if receives_setup(crate::install::installed(), &r) { fetch_setup(&link, &r, trial) } else { bytes(&link, &r.url, r.size, &r.sum, LARGEST).and_then(|b| replace(&exe(), &b, &r, trial)) };
        link.send(Msg::Updated(done));
    });
}
/// An installed copy lets the per-user setup put everything in place; a copy run from elsewhere stays where it is.
fn receives_setup(installed: bool, r: &Release) -> bool {
    installed && r.setup.is_some()
}
fn bytes(link: &Link, url: &str, size: u64, sum: &str, limit: u64) -> Result<Vec<u8>, String> {
    let mut told = 0;
    let part = |n: usize| {
        let p = (n as u64 * 100 / size.max(1)).min(100);
        if p >= told + 2 {
            told = p;
            link.send(Msg::Fetched(p as f32 / 100.0));
        }
    };
    let b = web::fetch(url, limit as usize, part).map_err(|e| e.message())?;
    if b.len() as u64 != size || sha256(&b) != sum {
        return Err(tr("What arrived is not what was published").into());
    }
    Ok(b)
}

/// Quietly run the downloaded setup once this copy has ended, then start the program again.
fn fetch_setup(link: &Link, r: &Release, trial: bool) -> Result<(), String> {
    let Some(setup) = &r.setup else { return Err(tr("That did not work").into()) };
    let bytes = bytes(link, &setup.url, setup.size, &setup.sum, LARGEST_SETUP)?;
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let file = dir.join(format!("velvet-setup-{pid}.exe"));
    let script = dir.join(format!("velvet-update-{pid}.ps1"));
    let fail = || tr("Velvet cannot change its own file:").to_string();
    std::fs::write(&file, &bytes).map_err(|e| format!("{} {e}", fail()))?;
    let body = helper_script(pid, &file, &exe(), trial);
    // Windows PowerShell reads a script without a byte order mark in the old code page, and paths may hold any letter.
    if let Err(e) = std::fs::write(&script, format!("\u{feff}{body}")) {
        let _ = std::fs::remove_file(&file);
        return Err(format!("{} {e}", fail()));
    }
    if let Err(e) = start_helper(&script) {
        let _ = std::fs::remove_file(&file);
        let _ = std::fs::remove_file(&script);
        return Err(format!("{} {e}", fail()));
    }
    Ok(())
}
fn ps_text(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}
fn helper_script(pid: u32, setup: &Path, exe: &Path, trial: bool) -> String {
    let again = if trial { " -ArgumentList '--try'" } else { "" };
    format!(
        "$ErrorActionPreference = 'SilentlyContinue'\n\
         try {{ $p = [System.Diagnostics.Process]::GetProcessById({pid}); if ($p) {{ [void]$p.WaitForExit(30000) }} }} catch {{}}\n\
         Start-Sleep -Milliseconds 2500\n\
         Start-Process -FilePath {setup} -ArgumentList @('/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/SP-','/CLOSEAPPLICATIONS','/FORCECLOSEAPPLICATIONS') -WindowStyle Hidden -Wait\n\
         Remove-Item -LiteralPath {setup} -Force\n\
         if (Test-Path -LiteralPath {exe}) {{ Start-Process -FilePath {exe}{again} }}\n\
         Remove-Item -LiteralPath $PSCommandPath -Force\n",
        setup = ps_text(&setup.to_string_lossy()),
        exe = ps_text(&exe.to_string_lossy()),
    )
}
fn start_helper(script: &Path) -> std::io::Result<Child> {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let powershell = PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    Command::new(powershell)
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"])
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0 | CREATE_NO_WINDOW.0)
        .spawn()
}

fn replace(exe: &Path, bytes: &[u8], r: &Release, trial: bool) -> Result<(), String> {
    let (new, old) = (new(exe), old(exe));
    let write = || {
        use std::io::Write;
        let mut f = std::fs::File::create(&new)?;
        f.write_all(bytes)?;
        f.sync_all()
    };
    // A folder that belongs to administrators, for example.
    write().map_err(|e| format!("{} {e}", tr("Velvet cannot change its own file:")))?;
    if says(&new).as_deref() != Some(&format!("{} {}", velvet_core::APP, r.version)) {
        let _ = std::fs::remove_file(&new);
        return Err(tr("The new version does not start on this computer").into());
    }
    make_room(&old, Duration::from_secs(30));
    // Windows lets a program that is running be renamed, but not overwritten.
    let swapped = std::fs::rename(exe, &old).and_then(|_| std::fs::rename(&new, exe).inspect_err(|_| drop(std::fs::rename(&old, exe))));
    swapped.map_err(|e| format!("{} {e}", tr("Velvet cannot change its own file:")))?;
    let mut c = Command::new(&old);
    c.args(["--handover", &std::process::id().to_string(), &r.version.to_string()]).args(trial.then_some("--try"));
    c.creation_flags(CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0).spawn().map(drop).map_err(|e| {
        let _ = std::fs::rename(exe, &new);
        let _ = std::fs::rename(&old, exe);
        e.to_string()
    })
}
/// Right after an update the program before it still watches over this one, and Windows keeps the file of whatever is running.
fn make_room(old: &Path, time: Duration) {
    let since = Instant::now();
    while std::fs::remove_file(old).is_err() && old.exists() && since.elapsed() < time {
        std::thread::sleep(Duration::from_millis(200));
    }
}
/// What a program answers to `--version`, if it does so within a moment.
fn says(exe: &Path) -> Option<String> {
    let mut p = Command::new(exe).arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0).spawn().ok()?;
    // Whoever looks for viruses wants to see a new program first, and may take a while.
    let end = wait(&mut p, Duration::from_secs(20));
    if end.is_none() {
        let _ = p.kill();
    }
    let out = p.wait_with_output().ok()?;
    end.filter(|ok| *ok).map(|_| String::from_utf8_lossy(&out.stdout).trim().to_string())
}
/// `Some(true)`: it has ended well. `None`: it is still running after that time.
fn wait(p: &mut Child, time: Duration) -> Option<bool> {
    let since = Instant::now();
    loop {
        if let Ok(Some(s)) = p.try_wait() {
            return Some(s.success());
        }
        if since.elapsed() > time {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The old program, started under its new name: wait for the running copy to end, start the new one,
/// and take its place again if it ends badly or never gets anywhere.
pub fn hand_over(pid: u32, version: &str, args: &[String]) {
    if !guard::ended(pid, Duration::from_secs(20)) {
        velvet_platform::wins::end(pid);
    }
    let me = exe();
    // velvet.old.exe → velvet.exe
    let exe = me.with_extension("").with_extension("exe");
    if exe == me {
        return;
    }
    let start = || Command::new(&exe).args(args).creation_flags(CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0).spawn();
    let ok = start().is_ok_and(|mut p| match wait(&mut p, Duration::from_secs(20)) {
        // Somebody may have closed it already.
        Some(ok) => ok,
        None if win::there() => true,
        None => {
            let _ = p.kill();
            false
        }
    });
    if ok {
        return;
    }
    // Its guard may still be busy with the taskbar, so the file can be renamed but not deleted.
    let _ = std::fs::remove_file(new(&exe));
    if std::fs::rename(&exe, new(&exe)).and_then(|_| std::fs::rename(&me, &exe)).is_ok() {
        let mut m: Memory = store::load(&memory_file());
        m.failed = version.into();
        let _ = store::save(&memory_file(), &m);
    }
    let _ = start();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_of_the_files() {
        let exe = Path::new(r"C:\Some.folder\velvet.exe");
        assert_eq!(new(exe), Path::new(r"C:\Some.folder\velvet.new.exe"));
        assert_eq!(old(exe).with_extension("").with_extension("exe"), exe);
    }
    /// Two updates in a row: the second one waits for the watch of the first to end.
    #[test]
    fn waits_for_a_file_in_use() {
        use std::os::windows::fs::OpenOptionsExt;
        let old = std::env::temp_dir().join(format!("velvet-room-{}.exe", std::process::id()));
        std::fs::write(&old, "the one before").unwrap();
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&old).unwrap();
        make_room(&old, Duration::from_millis(100));
        assert!(old.exists());
        let t = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            drop(held);
        });
        make_room(&old, Duration::from_secs(20));
        assert!(!old.exists());
        t.join().unwrap();
    }
    /// Something that is not the program must leave the running one alone.
    #[test]
    fn a_wrong_file_changes_nothing() {
        let dir = std::env::temp_dir().join(format!("velvet-update-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("velvet.exe");
        std::fs::write(&exe, "the old one").unwrap();
        let r = Release { version: release::Version(9, 9, 9), notes: vec![], url: String::new(), size: 0, sum: String::new(), setup: None, page: String::new() };
        assert!(replace(&exe, b"not a program", &r, false).is_err());
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "the old one");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn only_an_installed_copy_uses_the_setup() {
        let mut r = Release { version: release::Version(9, 9, 9), notes: vec![], url: String::new(), size: 0, sum: String::new(), setup: None, page: String::new() };
        assert!(!receives_setup(false, &r));
        r.setup = Some(release::Asset { url: String::new(), size: 1, sum: String::new() });
        assert!(!receives_setup(false, &r));
        assert!(receives_setup(true, &r));
        r.setup = None;
        assert!(!receives_setup(true, &r));
    }
    #[test]
    fn the_helper_waits_runs_the_setup_and_starts_again() {
        let script = helper_script(4242, Path::new(r"C:\A B\velvet-setup.exe"), Path::new(r"C:\Users\O'Brien\Velvet.exe"), false);
        assert!(script.contains("GetProcessById(4242)") && script.contains("WaitForExit(30000)"));
        assert!(script.contains("'C:\\A B\\velvet-setup.exe'"));
        assert!(script.contains("'C:\\Users\\O''Brien\\Velvet.exe'"));
        for flag in ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS"] {
            assert!(script.contains(flag), "{flag}");
        }
        assert!(!script.contains("--try"));
        assert!(helper_script(1, Path::new("s.exe"), Path::new("e.exe"), true).contains("-ArgumentList '--try'"));
    }
}

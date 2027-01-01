//! Everything written outside the data folder: starting with Windows and the installed copy.
//! All of it belongs to the current user and can be undone.
use crate::win::{call, Call};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use velvet_core::i18n::tr;
use velvet_core::APP;
use velvet_platform::{apps, util};
use windows::core::{w, Error, HSTRING};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::System::Threading::{CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS};
use windows::Win32::UI::WindowsAndMessaging::*;

type Done = windows::core::Result<()>;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Task Manager's switch for it.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const REMOVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Velvet";
const REMOVE_SETUP: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{6E3D7C2A-4B5F-49A1-9C6E-2A7D1B3E5F90}_is1";
/// The studio behind Velvet; `_kennji` stays the author.
const COMPANY: &str = "Vastellic Interactive Studios";

fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
fn wrong(m: impl std::fmt::Display) -> Error {
    Error::new(E_FAIL, m.to_string())
}

/// Whether what stands there still starts something.
fn starts(entry: &str) -> bool {
    let there = |p: &str| Path::new(p).is_file();
    there(&velvet_core::removal::split(entry, there).0)
}
pub fn autostart() -> bool {
    let off = util::reg_bytes(HKEY_CURRENT_USER, APPROVED, APP).is_some_and(|b| b.first().is_some_and(|b| b & 1 != 0));
    !off && util::reg_text(HKEY_CURRENT_USER, RUN, APP).is_some_and(|e| starts(&e))
}
/// The copy that was to start with Windows is gone or lies elsewhere now: then it is this one. Another copy that is
/// still there was chosen, and stays.
pub fn mend_autostart() {
    if util::reg_text(HKEY_CURRENT_USER, RUN, APP).is_some_and(|e| !starts(&e)) {
        let _ = util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &format!("\"{}\"", exe().display()));
    }
}
pub fn set_autostart(on: bool) -> Done {
    util::reg_delete(HKEY_CURRENT_USER, APPROVED, APP);
    if on {
        util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &format!("\"{}\"", exe().display()))
    } else {
        util::reg_delete(HKEY_CURRENT_USER, RUN, APP);
        Ok(())
    }
}

fn folder(var: &str, rest: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(var).unwrap_or_default()).join(rest)
}
fn home() -> PathBuf {
    util::default_install_dir()
}
fn shortcut() -> PathBuf {
    folder("APPDATA", r"Microsoft\Windows\Start Menu\Programs\Velvet.lnk")
}
fn desktop_shortcut() -> PathBuf {
    folder("USERPROFILE", r"Desktop\Velvet.lnk")
}

/// Ask the running copy to leave, and wait until its file is free.
fn stop(file: &Path) -> Done {
    call(Call::Quit);
    let free = || !file.exists() || std::fs::OpenOptions::new().write(true).open(file).is_ok();
    for _ in 0..30 {
        if free() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    // A guard or a hand-over copy may still hold the file after the shell has gone.
    util::stop_other_velvet_processes();
    for _ in 0..30 {
        if free() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(wrong(tr("Velvet is still running")))
}

/// Whether this is the installed copy, and not one that runs from where it was downloaded to.
/// Setup lets the user choose the folder, so the uninstaller beside the program also marks it as installed.
fn installed_at(exe: &Path, home: &Path) -> bool {
    exe == home.join("velvet.exe") || exe.parent().is_some_and(|dir| dir.join("unins000.exe").is_file())
}
pub fn installed() -> bool {
    util::install_dir().is_some() || installed_at(&exe(), &home())
}
/// Install from inside the running program. A second process does it, as this one has to leave for the installed copy.
pub fn begin() -> Done {
    Command::new(exe()).arg("--install").spawn().map(drop).map_err(wrong)
}
/// Copy this program to the user's programs, with a shortcut and an entry in Installed apps.
pub fn install() -> Done {
    // Shortcuts are written by a COM object.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let (from, to) = (exe(), home().join("velvet.exe"));
    if from != to {
        stop(&to)?;
        std::fs::create_dir_all(home()).map_err(wrong)?;
        std::fs::copy(&from, &to).map_err(wrong)?;
    }
    let path = to.to_string_lossy();
    apps::write_link(&shortcut(), &path, "", tr("A shell for Windows 11"))?;
    let size = to.metadata().map(|m| m.len() / 1024).unwrap_or(0) as u32;
    for (k, v) in [
        ("DisplayName", APP),
        ("DisplayVersion", env!("CARGO_PKG_VERSION")),
        ("Publisher", COMPANY),
        ("DisplayIcon", &path),
        ("InstallLocation", &home().to_string_lossy()),
        ("UninstallString", &format!("\"{path}\" --uninstall")),
    ] {
        util::reg_set_text(HKEY_CURRENT_USER, REMOVE, k, v)?;
    }
    for (k, v) in [("EstimatedSize", size), ("NoModify", 1), ("NoRepair", 1)] {
        util::reg_set_u32(HKEY_CURRENT_USER, REMOVE, k, v)?;
    }
    if from != to {
        // From now on Windows starts the installed copy, not the downloaded one.
        if util::reg_text(HKEY_CURRENT_USER, RUN, APP).is_some() {
            util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &format!("\"{path}\""))?;
        }
        let spawn = |flags: u32| Command::new(&to).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(flags).spawn();
        let base = CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0;
        spawn(base | CREATE_BREAKAWAY_FROM_JOB.0).or_else(|_| spawn(base)).map_err(wrong)?;
    }
    Ok(())
}

/// After an update: *Installed apps* in Windows should show the version that is there now.
pub fn refresh() {
    let dir = util::install_dir().unwrap_or_else(home);
    let to = dir.join("velvet.exe");
    if exe() != to || util::reg_text(HKEY_CURRENT_USER, REMOVE, "DisplayVersion").is_none() {
        return;
    }
    let size = to.metadata().map(|m| m.len() / 1024).unwrap_or(0) as u32;
    let _ = util::reg_set_text(HKEY_CURRENT_USER, REMOVE, "DisplayVersion", env!("CARGO_PKG_VERSION"));
    let _ = util::reg_set_u32(HKEY_CURRENT_USER, REMOVE, "EstimatedSize", size);
}

fn ps_text(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// A running program cannot delete its own folder. This waits until it has ended, then removes the whole tree.
fn schedule_remove_dir(dir: &Path) {
    schedule_remove_of(std::process::id(), dir);
}
fn schedule_remove_of(pid: u32, dir: &Path) {
    let script = std::env::temp_dir().join(format!("velvet-remove-{pid}.ps1"));
    let body = format!(
        "\u{feff}$ErrorActionPreference = 'SilentlyContinue'\n\
         try {{ $p = [System.Diagnostics.Process]::GetProcessById({pid}); if ($p) {{ [void]$p.WaitForExit(30000) }} }} catch {{}}\n\
         Start-Sleep -Milliseconds 300\n\
         for ($i = 0; $i -lt 30; $i++) {{\n\
         \x20 Remove-Item -LiteralPath {dir} -Recurse -Force\n\
         \x20 if (-not (Test-Path -LiteralPath {dir})) {{ break }}\n\
         \x20 Start-Sleep -Milliseconds 200\n\
         }}\n\
         Remove-Item -LiteralPath $PSCommandPath -Force\n",
        dir = ps_text(&dir.to_string_lossy()),
    );
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let powershell = PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let started = std::fs::write(&script, body).is_ok()
        && Command::new(powershell)
            .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"])
            .arg(&script)
            .current_dir(std::env::temp_dir())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NEW_PROCESS_GROUP.0 | CREATE_NO_WINDOW.0)
            .spawn()
            .is_ok();
    if !started {
        let _ = std::fs::remove_file(&script);
        let to = dir.join("velvet.exe");
        let line = format!("/C ping -n 3 127.0.0.1 >nul & del /q \"{}\" & rmdir /s /q \"{}\"", to.display(), dir.display());
        let _ = Command::new(util::system("cmd.exe")).raw_arg(line).current_dir(std::env::temp_dir()).creation_flags(CREATE_NO_WINDOW.0).spawn();
    }
}

/// Undo all of it: close every Velvet process first, then remove the program together with its settings and data.
pub fn uninstall() -> Done {
    let ask = |text: &str, kind| unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(APP), kind | MB_SETFOREGROUND) };
    if ask(tr("Remove Velvet from this computer?"), MB_YESNO | MB_ICONQUESTION) != IDYES {
        return Ok(());
    }
    let current = exe();
    // Setup installs an uninstaller beside the program; it knows about upgrades, shortcuts and its registry entry.
    if let Some(dir) = current.parent() {
        let uninstaller = dir.join("unins000.exe");
        if uninstaller.is_file() {
            let spawn = || Command::new(&uninstaller).args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]).creation_flags(CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0).spawn();
            if let Ok(_) = spawn() {
                // The uninstaller closes all Velvet processes, including this one, and deletes everything.
                return Ok(());
            }
        }
    }
    let home = home();
    let to = home.join("velvet.exe");
    // Ask the shell to leave gracefully, then make sure neither it nor its guard or hand-over copy remains.
    call(Call::Quit);
    std::thread::sleep(Duration::from_millis(500));
    util::stop_temp_helpers();
    util::stop_other_velvet_processes();
    util::clean_temp_files();
    crate::guard::give_back();
    let _ = set_autostart(false);
    let _ = std::fs::remove_file(shortcut());
    let _ = std::fs::remove_file(desktop_shortcut());
    crate::update::clean_beside(&to);
    if current != to {
        crate::update::clean_beside(&current);
    }
    let _ = util::reg_delete_tree(HKEY_CURRENT_USER, REMOVE);
    let _ = util::reg_delete_tree(HKEY_CURRENT_USER, REMOVE_SETUP);
    if std::env::var_os("VELVET_HOME").is_none() {
        let data = util::data_dir();
        let legacy = util::legacy_data_dir();
        let _ = std::fs::remove_dir_all(&data);
        if legacy != data {
            let _ = std::fs::remove_dir_all(&legacy);
        }
    }
    if current == to {
        schedule_remove_dir(&home);
    } else {
        let _ = std::fs::remove_file(&to);
        let _ = std::fs::remove_dir_all(&home);
    }
    ask(tr("Velvet has been removed."), MB_OK | MB_ICONINFORMATION);
    Ok(())
}

pub fn failed(e: &Error) {
    if std::env::var_os("VELVET_TEST").is_some() {
        return eprintln!("{e}");
    }
    unsafe {
        MessageBoxW(None, &HSTRING::from(e.message()), w!("Velvet"), MB_OK | MB_ICONERROR);
    }
}

#[cfg(test)]
mod tests {
    use super::{installed_at, schedule_remove_of, starts};
    use std::path::Path;

    #[test]
    fn notices_that_the_copy_to_start_is_gone() {
        let here = std::env::current_exe().unwrap().display().to_string();
        assert!(starts(&format!("\"{here}\"")) && starts(&here) && starts(&format!("\"{here}\" --later")));
        for gone in [format!("\"{here}.gone.exe\""), String::new(), r#""C:\Nowhere\velvet.exe"#.into()] {
            assert!(!starts(&gone), "{gone}");
        }
    }
    #[test]
    fn recognizes_an_installer_copy_in_any_folder() {
        let home = Path::new(r"C:\Users\A\AppData\Local\Programs\Velvet");
        assert!(installed_at(&home.join("velvet.exe"), home));
        let dir = std::env::temp_dir().join(format!("velvet-installed-{}", std::process::id()));
        let exe = dir.join("velvet.exe");
        assert!(!installed_at(&exe, home));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("unins000.exe"), "uninstaller").unwrap();
        assert!(installed_at(&exe, home));
        std::fs::remove_dir_all(&dir).unwrap();
    }
    #[test]
    fn a_folder_is_removed_after_its_program_has_ended() {
        let dir = std::env::temp_dir().join(format!("velvet-remove-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("nested")).unwrap();
        std::fs::write(dir.join("nested").join("data.txt"), "kept until removed").unwrap();
        let mut p = std::process::Command::new("cmd").args(["/C", "exit"]).spawn().unwrap();
        let pid = p.id();
        let _ = p.wait();
        schedule_remove_of(pid, &dir);
        let script = std::env::temp_dir().join(format!("velvet-remove-{pid}.ps1"));
        for _ in 0..120 {
            if !dir.exists() && !script.exists() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_file(&script);
        panic!("the folder or its removal script stayed behind");
    }
}

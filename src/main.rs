use core::fmt;
use std::{
    cmp::Reverse,
    env, fs, io,
    path::{Path, PathBuf},
    process,
    time::SystemTime,
};

use chrono::{DateTime, Local};
use inquire::{InquireError, Select};

struct Session {
    id: String,
    modified: Option<SystemTime>,
}

impl fmt::Display for Session {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.modified {
            Some(t) => {
                let dt: DateTime<Local> = t.into();
                write!(f, "{} {}", dt.format("%Y-%m-%d %H:%M"), self.id)
            }
            None => write!(f, "{:16} {}", "-", self.id),
        }
    }
}

fn main() {
    // ホームディレクトリを取得
    let home_dir = env::var("HOME").expect("failed to get env HOME");

    // カレントディレクトリを取得
    let cwd = env::current_dir().expect("failed to get current directory");

    // セッションディレクトリを取得
    let session_dir = Path::new(&home_dir)
        .join(".claude")
        .join("projects")
        .join(encode_project_path(&cwd));

    // セッションファイルを取得
    let paths: Vec<PathBuf> = match read_dir(&session_dir) {
        Ok(s) => s
            .into_iter()
            .filter(|p| p.is_file() && p.extension().is_some_and(|ext| ext == "jsonl"))
            .collect(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(e) => {
            eprintln!("cannot read {}: {}", session_dir.display(), e);
            process::exit(1);
        }
    };

    // パスをSession(IDと更新日時)に変換
    let mut sessions: Vec<Session> = paths
        .iter()
        .filter_map(|p| {
            let id = p.file_stem()?.to_string_lossy().into_owned();
            let modified = fs::metadata(p).and_then(|m| m.modified()).ok();
            Some(Session { id, modified })
        })
        .collect();

    // 更新日時の新しい順に並べる
    sessions.sort_by_cached_key(|s| Reverse(s.modified));

    // セッションが無ければ終了
    if sessions.is_empty() {
        eprintln!("no sessions found in {}", session_dir.display());
        process::exit(1);
    }

    // 選択肢を表示
    let ans = Select::new("Select a session", sessions)
        .with_vim_mode(true)
        .prompt();

    // 選択したセッションを表示
    match ans {
        Ok(session) => println!("{}", session.id),
        Err(InquireError::OperationCanceled | InquireError::OperationInterrupted) => {
            process::exit(130);
        }
        Err(e) => {
            eprintln!("failed to select a session: {}", e);
            process::exit(1);
        }
    }
}

fn encode_project_path(path: &Path) -> String {
    path.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn read_dir(path: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = Vec::new();
    for item in fs::read_dir(path)? {
        files.push(item?.path());
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_project_path() {
        let expected = "-tmp-claude-1000-my-app-v2";
        let result = encode_project_path(Path::new("/tmp/claude-1000/my_app v2"));
        assert_eq!(result, expected)
    }
}

use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process,
};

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

    // セッション一覧を取得
    let sessions = match read_dir(&session_dir) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(e) => {
            eprintln!("cannot read {}:  {}", session_dir.display(), e);
            process::exit(1);
        }
    };

    for session in sessions {
        if session.is_file() && session.extension().is_some_and(|ext| ext == "jsonl") {
            let session_file = session.file_stem().expect("failed to get file name");
            println!("{}", session_file.display());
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

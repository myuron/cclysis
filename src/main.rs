use std::{env, path::Path};

fn main() {
    let cwd = env::current_dir().expect("failed to get current directory");
    let project_dir_name = encode_project_path(&cwd);
    println!("{project_dir_name}");
}

fn encode_project_path(path: &Path) -> String {
    path.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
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

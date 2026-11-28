use serde::Serialize;
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FileChange {
    pub path: String,
    pub old_path: Option<String>,
    pub status: String,
    pub area: String,
}
pub fn status(data: &[u8]) -> Vec<FileChange> {
    let mut result = Vec::new();
    let mut records = data.split(|b| *b == 0).filter(|s| !s.is_empty());
    while let Some(row) = records.next() {
        if row.len() < 4 {
            continue;
        }
        let x = row[0] as char;
        let y = row[1] as char;
        let path = String::from_utf8_lossy(&row[3..]).into_owned();
        let old = if x == 'R' || x == 'C' || y == 'R' || y == 'C' {
            records
                .next()
                .map(|s| String::from_utf8_lossy(s).into_owned())
        } else {
            None
        };
        for (code, area) in [(x, "staged"), (y, "unstaged")] {
            if code != ' ' && code != '?' {
                result.push(FileChange {
                    path: path.clone(),
                    old_path: old.clone(),
                    status: code.to_string(),
                    area: area.into(),
                });
            }
        }
        if x == '?' {
            result.push(FileChange {
                path,
                old_path: None,
                status: "?".into(),
                area: "untracked".into(),
            });
        }
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_both_areas_and_renames() {
        let rows = status("MM src/a.ts\0R  new name\0old name\0?? 中文.txt\0".as_bytes());
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[1].area, "unstaged");
        assert_eq!(rows[2].old_path.as_deref(), Some("old name"));
        assert_eq!(rows[3].area, "untracked");
    }
}

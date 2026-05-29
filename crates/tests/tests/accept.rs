use std::{fs, path::Path};

#[test]
fn accept_wip() {
    let wip_dir = Path::new("wip");
    let cases_dir = Path::new("tests/cases");

    if !wip_dir.exists() {
        return;
    }

    for entry in fs::read_dir(wip_dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();

        if let Some(file_name) = path.file_name() {
            if file_name != ".gitignore" {
                let target = cases_dir.join(file_name);

                fs::create_dir_all(&cases_dir).unwrap();
                fs::rename(&path, &target).unwrap();
            }
        }
    }

    fs::remove_dir_all(wip_dir).unwrap();
}

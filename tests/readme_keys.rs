//! Every config key Spaces reads is documented in both READMEs.

use spaces::config::{App, Config, DesktopDir, default_json};

fn paths(prefix: &str, v: &serde_json::Value, out: &mut Vec<String>) {
    match v {
        serde_json::Value::Object(m) => {
            for (k, child) in m {
                let p = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}")
                };
                out.push(p.clone());
                if p != "keys" {
                    paths(&p, child, out);
                }
            }
        }
        serde_json::Value::Array(items) => {
            if let Some(first) = items.first() {
                paths(&format!("{prefix}[]"), first, out);
            }
        }
        _ => {}
    }
}

#[test]
fn readme_documents_every_key() {
    // The default has no apps, so document a space that uses every field.
    let mut cfg: Config = spaces::config::parse(&default_json()).unwrap();
    cfg.spaces[0].wallpaper = Some(r"C:\wp.jpg".into());
    cfg.spaces[0].desklet = Some("work".into());
    cfg.spaces[0].desktop = DesktopDir::Auto;
    cfg.spaces[0].apps = vec![App {
        run: "code".into(),
        args: Some(".".into()),
        cwd: Some(r"C:\src".into()),
        exe: "Code.exe".into(),
    }];
    let v = serde_json::to_value(&cfg).unwrap();
    let mut all = Vec::new();
    paths("", &v, &mut all);
    assert!(all.contains(&"spaces[].apps[].match".to_string()));
    for name in ["README.md", "README.tr.md"] {
        let text = std::fs::read_to_string(name).unwrap_or_default();
        for p in &all {
            assert!(text.contains(&format!("`{p}`")), "{name} misses `{p}`");
        }
    }
}

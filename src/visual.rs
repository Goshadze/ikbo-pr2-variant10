use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::apt::DepMap;

/// Описывает все рёбра между посещёнными пакетами.
pub fn plantuml(data: &DepMap, order: &[String]) -> String {
    let ids: BTreeMap<_, _> = order
        .iter()
        .enumerate()
        .map(|(i, name)| (name, i))
        .collect();
    let mut text = String::from("@startuml\nleft to right direction\n");
    for (i, name) in order.iter().enumerate() {
        let label = name
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace(['\n', '\r'], " ");
        text.push_str(&format!("rectangle \"{label}\" as n{i}\n"));
    }
    let mut edges = BTreeSet::new();
    for name in order {
        for dep in data.get(name).into_iter().flatten() {
            if let Some(target) = ids.get(dep) {
                edges.insert((ids[name], *target));
            }
        }
    }
    for (source, target) in edges {
        text.push_str(&format!("n{source} --> n{target}\n"));
    }
    text.push_str("@enduml\n");
    text
}

/// Печатает дерево первого обнаружения BFS без повторных узлов.
pub fn ascii_tree(order: &[String], parents: &BTreeMap<String, String>) -> String {
    let mut text = String::new();
    let Some(root) = order.first() else {
        return text;
    };
    let mut stack = vec![(root, String::new(), String::new())];
    while let Some((node, prefix, branch)) = stack.pop() {
        text.push_str(&format!("{prefix}{branch}{node}\n"));
        let children: Vec<_> = order
            .iter()
            .filter(|name| parents.get(*name) == Some(node))
            .collect();
        let next = if branch.is_empty() {
            prefix.clone()
        } else {
            format!("{prefix}{}", if branch == "`-- " { "    " } else { "|   " })
        };
        for (index, child) in children.iter().enumerate().rev() {
            let branch = if index + 1 == children.len() {
                "`-- "
            } else {
                "|-- "
            };
            stack.push((child, next.clone(), branch.to_string()));
        }
    }
    text
}

/// Сохраняет исходник PlantUML и проверенное изображение PNG.
pub fn render(text: &str, output: &str) -> Result<(), Box<dyn Error>> {
    let path = Path::new(output);
    if path.extension().and_then(|ext| ext.to_str()) != Some("png") {
        return Err("имя выходного файла должно оканчиваться на .png".into());
    }
    let source = path.with_extension("puml");
    fs::write(&source, text)?;
    let result = Command::new("plantuml")
        .args(["-pipe", "-tpng"])
        .stdin(Stdio::from(fs::File::open(&source)?))
        .output()
        .map_err(|error| format!("не удалось запустить plantuml: {error}"))?;
    if !result.status.success() || !result.stdout.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(format!(
            "ошибка PlantUML: {}",
            String::from_utf8_lossy(&result.stderr)
        )
        .into());
    }
    fs::write(path, result.stdout)?;
    Ok(())
}

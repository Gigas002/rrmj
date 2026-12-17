use std::path::PathBuf;

use super::*;

fn entry(title: &str, tags: &[&str]) -> ScenarioEntry {
    ScenarioEntry {
        path: PathBuf::from(title),
        id: title.into(),
        title: title.into(),
        description: "about".into(),
        tags: tags.iter().map(|t| (*t).to_string()).collect(),
    }
}

#[test]
fn tags_lead_the_label_and_the_filter_leads_the_footer() {
    let calls = entry("Chi", &["calls", "chi"]);
    let plain = entry("Pinfu", &[]);
    let lines = props(&[&calls, &plain], 0, Some("calls"), Vec::new());
    assert_eq!(
        lines[0],
        MenuLine::Item {
            label: "[calls,chi] Chi".into(),
            detail: Some("about".into()),
            selected: true
        }
    );
    assert!(matches!(&lines[1], MenuLine::Item { label, .. } if label == "Pinfu"));
    assert_eq!(
        lines[3],
        MenuLine::Hint("[calls] f cycle tag filter  i import from path".into())
    );
}

#[test]
fn none_shows_the_empty_lines() {
    let empty = vec![MenuLine::Text("No scenarios found.".into())];
    assert_eq!(props(&[], 0, None, empty.clone()), empty);
}

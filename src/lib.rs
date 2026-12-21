//! Arrange the Icon Manager: the tab order and the tab it opens on, how the icon library is grouped, its details and row tools, where Recently Added sits, and the icon maker's fields and Save buttons.
//! Tenko draws every icon from its own library and runs every save, copy, rename, move and delete. Changing the layout never changes an icon or clears the maker.
use serde_json::{json, Value};
use tenko_layout_sdk::bindings;

// Action, short caption and public icon. An empty icon keeps Tenko's glyph.
// Edit the last two values or reorder the layout below. Actions stay local.
const BUTTONS: &[(&str, &str, &str)] = &[
    ("organizer", "Library", "folder"),
    ("maker", "Maker", "edit"),
    ("top", "Tabs above", ""),
    ("bottom", "Tabs below", ""),
];

fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "make" => &["maker", "organizer"],
        "dock" => &["top", "bottom", "organizer", "maker"],
        _ => &["organizer", "maker"],
    }
}

// One Icon Manager. Tenko fills the library and the maker from its own icons and runs each action.
struct View {
    // Top to bottom, which also orders the tabs. "library" (the Library tab) and "maker-form" (the Maker tab)
    // are required. The first of the two is the tab the panel opens on, the first time it opens.
    // "recent" is optional: before "library" it puts Recently Added above the library, after it below.
    sections: &'static [&'static str],
    // How the library is grouped: "category" (Tenko's nested categories), "source" (System, Emoji,
    // User Defined and Plugins) or "format" (SVG, PNG and Emoji). Empty: one list by name.
    // Grouping by source or format only arranges rows: drag an icon into a category in the category grouping.
    group: &'static str,
    // Details after the name, in order: "preview", "format", "uid", "category". Each at most once.
    // Tenko keeps its own column titles. A header that differs follows Tenko's title in the column's
    // tooltip: up to 36 characters, starting with a letter or digit.
    columns: &'static [(&'static str, &'static str)],
    // Tools on library rows: "edit" (Edit SVG, on your own SVG icons) and "copy" (Copy to My Icons, on plugin
    // icons). A row offers at most one of them, so their order never shows. A tool left out is not offered.
    library: &'static [&'static str],
    // Tools on Recently Added rows: "edit", or none.
    recent: &'static [&'static str],
    // The maker's fields, in order, each with a caption: "mode" (the Paste or AI switch), "source" (the image,
    // required), "preview", "svg" (the SVG editor), "name" (required, with the Save buttons) and "category".
    // A field left out is hidden and its stored value is never written. Without "mode" the maker takes
    // pasted, dropped or chosen images. Tenko keeps its own labels: a caption that differs shows in the
    // field's tooltip. The status line always shows.
    maker: &'static [(&'static str, &'static str)],
    // The Save buttons beside the name, in order: "save" (required) and "save-new" (Save as New, shown while
    // an icon is open for editing).
    saves: &'static [&'static str],
}

// Tenko's own Icon Manager: Library first with Recently Added on top, nested categories, Preview, Format and UID.
const BROWSE: View = View {
    sections: &["recent", "library", "maker-form"],
    group: "category",
    columns: &[("preview", "Preview"), ("format", "Format"), ("uid", "UID")],
    library: &["edit", "copy"],
    recent: &["edit"],
    maker: &[("mode", "Paste or AI"), ("source", "Image"), ("preview", "Preview"), ("svg", "SVG"), ("name", "Name"), ("category", "Category")],
    saves: &["save", "save-new"],
};

// Opens on the Maker, with the name and category right after the image. The library is grouped
// by file format, shows each icon's category, and has Recently Added below it.
const MAKE: View = View {
    sections: &["maker-form", "library", "recent"],
    group: "format",
    columns: &[("preview", "Preview"), ("category", "Category"), ("format", "Format")],
    library: &["edit", "copy"],
    recent: &["edit"],
    maker: &[("mode", "Paste or AI"), ("source", "Image"), ("name", "Name"), ("category", "Category"), ("preview", "Preview"), ("svg", "SVG")],
    saves: &["save", "save-new"],
};

// The library grouped by source with each icon's category, and no Recently Added.
const DOCK: View = View {
    sections: &["library", "maker-form"],
    group: "source",
    columns: &[("preview", "Preview"), ("category", "Category"), ("uid", "UID")],
    library: &["copy", "edit"],
    recent: &[],
    maker: &[("mode", "Paste or AI"), ("source", "Image"), ("preview", "Preview"), ("svg", "SVG"), ("name", "Name"), ("category", "Category")],
    saves: &["save", "save-new"],
};

fn view(layout: &str) -> &'static View {
    match layout {
        "make" => &MAKE,
        "dock" => &DOCK,
        _ => &BROWSE,
    }
}

// Row tool, short caption and public icon. Empty values keep Tenko's description and glyph.
// A caption adds to Tenko's description. An icon needs a caption: "edit" for edit, "copy" for copy.
const ROW_TOOLS: &[(&str, &str, &str)] = &[("edit", "", ""), ("copy", "", "")];

// Save button, short caption and public icon. Empty values keep Tenko's words: Save (Update while an icon
// is open for editing) and Save as New. A caption turns the button into an icon whose tooltip adds it to
// Tenko's words. An icon needs a caption: "check-circle" for save, "plus" or "copy" for save-new.
const SAVE_BUTTONS: &[(&str, &str, &str)] = &[("save", "", ""), ("save-new", "", "")];

// The shortcut row above the list. Tenko binds each action to the matching
// local command and adds its description to the tooltip.
fn toolbar(settings: &Value) -> Result<Vec<Value>, String> {
    let layout = tools(settings["layout"].as_str().unwrap_or_default());
    let first = settings["first"].as_str().filter(|key| BUTTONS.iter().any(|b| b.0 == *key));
    let style = settings["toolbar"].as_str().unwrap_or_default();
    let count = if style == "compact" { 2 } else { BUTTONS.len() };
    let mut nodes = vec![json!({"id":"tools","kind":"row","parent":null,"props":{"wrap":true}})];
    let others = layout.iter().copied().filter(|key| Some(*key) != first);
    for id in first.into_iter().chain(others).take(count) {
        let &(_, caption, icon) = BUTTONS.iter().find(|b| b.0 == id).ok_or("Unknown shortcut")?;
        let mut button = json!({"action":id, "label":id, "size":"compact"});
        if style != "system" {
            button["iconOnly"] = json!(true);
            button["label"] = json!(caption);
            if !icon.is_empty() { button["icon"] = json!(icon); }
        }
        nodes.push(json!({"id":id, "kind":"button", "parent":"tools", "props":button}));
    }
    Ok(nodes)
}

// True when a name appears twice.
fn repeated(names: &[&str]) -> bool {
    names.iter().enumerate().any(|(at, name)| names[..at].contains(name))
}

// A button's look: the short caption and public icon from ROW_TOOLS or SAVE_BUTTONS, or Tenko's own.
fn look(button: &mut Value, table: &[(&str, &str, &str)], name: &str) {
    if let Some(&(_, caption, icon)) = table.iter().find(|b| b.0 == name && !b.1.is_empty()) {
        button["iconOnly"] = json!(true);
        button["label"] = json!(caption);
        if !icon.is_empty() { button["icon"] = json!(icon); }
    }
}

// Declare the Icon Manager after the shortcuts: the details, then each section in order. The library
// and Recently Added declare their grouping and row tools, the maker its fields and Save buttons.
// No icon, name, path or count is sent.
fn declare(nodes: &mut Vec<Value>, view: &View) -> Result<(), String> {
    // A misspelt, repeated or missing name fails the render, so the panel never changes without notice.
    if view.sections.iter().any(|id| !["recent", "library", "maker-form"].contains(id)) || repeated(view.sections)
        || !view.sections.contains(&"library") || !view.sections.contains(&"maker-form") {
        return Err("Unknown, repeated or missing Icon Manager section".into());
    }
    if !["", "category", "source", "format"].contains(&view.group) {
        return Err("Unknown library grouping".into());
    }
    let fields: Vec<&str> = view.columns.iter().map(|column| column.0).collect();
    if fields.iter().any(|field| !["preview", "format", "uid", "category"].contains(field)) || repeated(&fields) {
        return Err("Unknown or repeated library detail".into());
    }
    if view.library.iter().any(|tool| !["edit", "copy"].contains(tool)) || repeated(view.library)
        || view.recent.iter().any(|tool| *tool != "edit") || repeated(view.recent) {
        return Err("Unknown or repeated row tool".into());
    }
    let parts: Vec<&str> = view.maker.iter().map(|part| part.0).collect();
    if parts.iter().any(|part| !["mode", "source", "preview", "svg", "name", "category"].contains(part)) || repeated(&parts)
        || !parts.contains(&"source") || !parts.contains(&"name") {
        return Err("Unknown, repeated or missing maker field".into());
    }
    if view.saves.iter().any(|save| !["save", "save-new"].contains(save)) || repeated(view.saves) || !view.saves.contains(&"save") {
        return Err("Unknown, repeated or missing Save button".into());
    }
    let glyphs: [(&str, &[&str]); 4] = [("edit", &["edit"]), ("copy", &["copy"]), ("save", &["check-circle"]), ("save-new", &["plus", "copy"])];
    for &(name, caption, icon) in ROW_TOOLS.iter().chain(SAVE_BUTTONS) {
        let allowed = glyphs.iter().find(|glyph| glyph.0 == name).map(|glyph| glyph.1).ok_or("Unknown tool or button look")?;
        if !icon.is_empty() && (caption.is_empty() || !allowed.contains(&icon)) {
            return Err("Unknown tool or button icon, or an icon without a caption".into());
        }
    }
    nodes.push(json!({"id":"view", "kind":"column", "parent":null, "props":{}}));
    nodes.push(json!({"id":"columns", "kind":"row", "parent":"view", "props":{}}));
    for &(field, header) in view.columns {
        nodes.push(json!({"id":format!("columns.{field}"), "kind":"text", "parent":"columns", "props":{"text":header}}));
    }
    for &section in view.sections {
        nodes.push(json!({"id":section, "kind":"column", "parent":"view", "props":{}}));
        if section == "maker-form" {
            // The maker's fields with their captions, then its Save buttons. Both are affirmative.
            for &(field, caption) in view.maker {
                nodes.push(json!({"id":format!("maker-form.{field}"), "kind":"text", "parent":"maker-form", "props":{"text":caption}}));
            }
            nodes.push(json!({"id":"maker-form.actions", "kind":"actions", "parent":"maker-form", "props":{}}));
            for &save in view.saves {
                let mut button = json!({"action":save, "label":save, "decision":"affirmative"});
                look(&mut button, SAVE_BUTTONS, save);
                nodes.push(json!({"id":format!("maker-form.{save}"), "kind":"button", "parent":"maker-form.actions", "props":button}));
            }
            continue;
        }
        if section == "library" && !view.group.is_empty() {
            nodes.push(json!({"id":format!("library.by-{}", view.group), "kind":"row", "parent":"library", "props":{}}));
        }
        // The icon row stays the section's last child, with its tools in order.
        let row = format!("{section}.row");
        nodes.push(json!({"id":row, "kind":"row", "parent":section, "props":{}}));
        let names = if section == "library" { view.library } else { view.recent };
        if names.is_empty() { continue; }
        let lane = format!("{row}.tools");
        nodes.push(json!({"id":lane, "kind":"row", "parent":row, "props":{}}));
        for &tool in names {
            let mut button = json!({"action":tool, "label":tool});
            look(&mut button, ROW_TOOLS, tool);
            nodes.push(json!({"id":format!("{row}.{tool}"), "kind":"button", "parent":lane, "props":button}));
        }
    }
    Ok(())
}

struct Panel;

impl bindings::exports::nucleus::public_widget::widget::Guest for Panel {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        let input: Value = serde_json::from_str(&props).map_err(|_| "Invalid panel settings")?;
        // Older desktops get the original buttons.
        if input["panelToolbarVersion"].as_u64() != Some(1) {
            return tenko_layout_sdk::render(&props, tools);
        }
        let settings = &input["settings"];
        let mut nodes = toolbar(settings)?;
        if input["panelViewVersion"].as_u64().is_some_and(|version| version >= 1) {
            declare(&mut nodes, view(settings["layout"].as_str().unwrap_or_default()))?;
        }
        Ok(json!({"version":4, "nodes":nodes}).to_string())
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> { Ok(None) }
}

bindings::export!(Panel with_types_in bindings);

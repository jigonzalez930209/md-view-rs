//! Translated labels for the widgets painted by the editor.
//!
//! The editor has no translation catalog. The application resolves [`WIDGET_LABELS`] when
//! the language changes and stores the result in the egui context; a label without a
//! translation is shown as written in the source.

use std::collections::HashMap;
use std::sync::Arc;

use crisol::egui::{Context, Id};

/// Every label the widgets look up.
pub const WIDGET_LABELS: &[&str] = &[
    "All",
    "Close",
    "Find",
    "Go",
    "Go to line",
    "Match case",
    "Next match",
    "No results",
    "Previous match",
    "Replace",
    "Replace with",
    "Toggle replace",
    "Use regular expression",
    "Whole word",
    "of",
    "result",
];

type Labels = Arc<HashMap<&'static str, String>>;

fn key() -> Id {
    Id::unique("mdview_widget_labels")
}

/// Store the translations of [`WIDGET_LABELS`].
pub fn set_widget_labels(ctx: &Context, translate: impl Fn(&str) -> String) {
    let labels: Labels = Arc::new(
        WIDGET_LABELS
            .iter()
            .map(|source| (*source, translate(source)))
            .collect(),
    );
    ctx.data_mut(|data| data.insert_temp(key(), labels));
}

/// The translation of a label, or the label itself.
pub fn widget_label(ctx: &Context, source: &str) -> String {
    debug_assert!(WIDGET_LABELS.contains(&source), "{source} is not in WIDGET_LABELS");
    ctx.data(|data| data.get_temp::<Labels>(key()))
        .and_then(|labels| labels.get(source).cloned())
        .unwrap_or_else(|| source.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_fall_back_to_the_source_text() {
        let ctx = Context::default();
        assert_eq!(widget_label(&ctx, "Find"), "Find");
        set_widget_labels(&ctx, |source| format!("<{source}>"));
        assert_eq!(widget_label(&ctx, "Find"), "<Find>");
    }
}

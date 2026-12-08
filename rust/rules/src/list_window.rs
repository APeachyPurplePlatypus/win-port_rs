//! The window that lists other windows by their handles.

/// The handles of the windows listed, the first `count` of them in use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListWindow {
    pub count: i16,
    pub item_windows: Vec<i16>,
}

/// The original's `list_has_item`: whether one of the windows listed has the given handle.
///
/// Panics when the search goes past the items the list has room for, which a count above
/// that room lets it do.
pub fn list_has_item(list: &ListWindow, window: i16) -> i16 {
    let in_use = usize::try_from(list.count).unwrap_or(0);
    let is_listed = list
        .item_windows
        .iter()
        .take(in_use)
        .any(|item_window| *item_window == window);
    assert!(
        is_listed || in_use <= list.item_windows.len(),
        "list_has_item reads item {0} of {0}",
        list.item_windows.len()
    );
    i16::from(is_listed)
}

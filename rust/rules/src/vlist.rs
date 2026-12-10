//! A list of values, linked both ways, with a cursor that walks it from the head.
//!
//! The original allocates each item on its own and links them by address. Here a list keeps
//! its items itself and links them by their place among the items it has made; an item let
//! go of keeps its place, empty, so that no other item moves.

/// Where a list keeps one of its items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemRef(usize);

/// One value of a list, with the items before and after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VListItem<T> {
    pub value: T,
    pub next: Option<ItemRef>,
    pub prev: Option<ItemRef>,
}

/// A list of values. A value equal to `T::default()` stands for the original's null
/// pointer, which is also what the list answers at its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VList<T> {
    items: Vec<Option<VListItem<T>>>,
    pub first: Option<ItemRef>,
    pub last: Option<ItemRef>,
    pub cur: Option<ItemRef>,
}

impl<T: Copy + Default> VList<T> {
    /// The item kept at `item`. Panics for one the list has let go of, which the original
    /// would read from freed memory.
    pub fn item(&self, item: ItemRef) -> &VListItem<T> {
        self.items[item.0]
            .as_ref()
            .unwrap_or_else(|| panic!("a list reads its item {} after letting it go", item.0))
    }

    fn item_mut(&mut self, item: ItemRef) -> &mut VListItem<T> {
        self.items[item.0]
            .as_mut()
            .unwrap_or_else(|| panic!("a list changes its item {} after letting it go", item.0))
    }

    /// The original's `new VListItem`.
    fn make_item(&mut self) -> ItemRef {
        self.items.push(Some(vlist_item_ctor()));
        ItemRef(self.items.len() - 1)
    }

    /// The original's `delete` of an item.
    fn let_go_of(&mut self, item: ItemRef) {
        let released = self.items[item.0]
            .take()
            .unwrap_or_else(|| panic!("a list lets go of its item {} twice", item.0));
        vlist_item_dtor(released);
    }

    fn value_at(&self, item: Option<ItemRef>) -> T {
        item.map_or_else(T::default, |item| self.item(item).value)
    }

    fn set_next(&mut self, item: ItemRef, next: Option<ItemRef>) {
        vlist_item_set_next(self.item_mut(item), next);
    }

    fn set_prev(&mut self, item: ItemRef, prev: Option<ItemRef>) {
        vlist_item_set_prev(self.item_mut(item), prev);
    }

    fn set_value(&mut self, item: ItemRef, value: T) {
        vlist_item_set_list_item(self.item_mut(item), value);
    }
}

/// The original's `VList_ctor`: an empty list.
pub fn vlist_ctor<T>() -> VList<T> {
    VList {
        items: Vec::new(),
        first: None,
        last: None,
        cur: None,
    }
}

/// The original's `VList_dtor`: lets go of every item of the list.
pub fn vlist_dtor<T: Copy + Default>(list: &mut VList<T>) {
    vlist_clear_list(list);
}

/// The original's `VListItem_ctor`: an item holding nothing, linked to nothing.
pub fn vlist_item_ctor<T: Default>() -> VListItem<T> {
    VListItem {
        value: T::default(),
        next: None,
        prev: None,
    }
}

/// The original's `VListItem_dtor`: does nothing.
pub fn vlist_item_dtor<T>(_item: VListItem<T>) {}

/// The original's `VListItem_SetListItem`: gives an item its value.
pub fn vlist_item_set_list_item<T>(item: &mut VListItem<T>, value: T) {
    item.value = value;
}

/// The original's `VListItem_SetNext`: links an item to the one after it.
pub fn vlist_item_set_next<T>(item: &mut VListItem<T>, next: Option<ItemRef>) {
    item.next = next;
}

/// The original's `VListItem_SetPrev`: links an item to the one before it.
pub fn vlist_item_set_prev<T>(item: &mut VListItem<T>, prev: Option<ItemRef>) {
    item.prev = prev;
}

/// The original's `vlist_item_next`: the item after an item.
pub fn vlist_item_next<T>(item: &VListItem<T>) -> Option<ItemRef> {
    item.next
}

/// The original's `vlist_item_prev`: the item before an item.
pub fn vlist_item_prev<T>(item: &VListItem<T>) -> Option<ItemRef> {
    item.prev
}

/// The original's `VList_IsEmpty`: whether the list has no head.
pub fn vlist_is_empty<T>(list: &VList<T>) -> bool {
    list.first.is_none()
}

/// The original's `VList_Add`: puts a value at the end of the list and the cursor on it.
pub fn vlist_add<T: Copy + Default>(list: &mut VList<T>, value: T) {
    let added = list.make_item();
    if vlist_is_empty(list) {
        list.first = Some(added);
        list.last = Some(added);
        list.cur = Some(added);
        list.set_value(added, value);
        return;
    }
    list.set_value(added, value);
    let last = list
        .last
        .expect("VList_Add finds a list with a head and no last item");
    list.set_prev(added, Some(last));
    list.set_next(last, Some(added));
    list.last = Some(added);
    list.cur = list.last;
}

/// The original's `VList_insert`: puts a value before the cursor's item and the cursor on
/// it; at the end of the list where the cursor is on no item.
pub fn vlist_insert<T: Copy + Default>(list: &mut VList<T>, value: T) {
    let cursor = match list.cur {
        Some(cursor) if !vlist_is_empty(list) => cursor,
        _ => {
            vlist_add(list, value);
            return;
        }
    };
    let inserted = list.make_item();
    if list.cur == list.first {
        list.set_prev(cursor, Some(inserted));
        list.set_value(inserted, value);
        list.set_next(inserted, Some(cursor));
        list.cur = Some(inserted);
        list.first = list.cur;
        return;
    }
    let before = vlist_item_prev(list.item(cursor))
        .expect("VList_insert finds an item after the head with none before it");
    list.set_next(before, Some(inserted));
    list.set_prev(cursor, Some(inserted));
    list.set_value(inserted, value);
    list.set_prev(inserted, Some(before));
    list.set_next(inserted, Some(cursor));
    list.cur = Some(inserted);
}

/// The original's `VList_Head`: puts the cursor on the head and answers its value, or the
/// null value for an empty list.
pub fn vlist_head<T: Copy + Default>(list: &mut VList<T>) -> T {
    if list.first.is_none() {
        return T::default();
    }
    list.cur = list.first;
    list.value_at(list.first)
}

/// The original's `VList_Next`: moves the cursor on and answers the value it comes to, or
/// the null value past the end or with the cursor on no item.
pub fn vlist_next<T: Copy + Default>(list: &mut VList<T>) -> T {
    let Some(cursor) = list.cur else {
        return T::default();
    };
    list.cur = vlist_item_next(list.item(cursor));
    list.value_at(list.cur)
}

/// The original's `VList_Remove`: lets go of the cursor's item and puts the cursor on the
/// item after it, or on the new last item where it was the last.
pub fn vlist_remove<T: Copy + Default>(list: &mut VList<T>) {
    let cursor = match list.cur {
        Some(cursor) if !vlist_is_empty(list) => cursor,
        _ => return,
    };
    let before = vlist_item_prev(list.item(cursor));
    let after = vlist_item_next(list.item(cursor));
    match (before, after) {
        (None, None) => {
            list.let_go_of(cursor);
            list.first = None;
            list.last = None;
            list.cur = None;
        }
        (None, Some(after)) => {
            list.first = Some(after);
            list.set_prev(after, None);
            list.let_go_of(cursor);
            list.cur = list.first;
        }
        (Some(before), None) => {
            list.last = Some(before);
            list.set_next(before, None);
            list.let_go_of(cursor);
            list.cur = list.last;
        }
        (Some(before), Some(after)) => {
            list.set_next(before, Some(after));
            list.set_prev(after, Some(before));
            list.let_go_of(cursor);
            list.cur = Some(after);
        }
    }
}

/// The original's `VList_ClearList`: lets go of every item, from the head.
pub fn vlist_clear_list<T: Copy + Default>(list: &mut VList<T>) {
    vlist_head(list);
    while list.cur.is_some() {
        vlist_remove(list);
    }
}

/// The original's `VList_Count`: how many values there are before the first null one,
/// counted in 16 bits. The cursor is left past the last value counted.
pub fn vlist_count<T: Copy + Default + PartialEq>(list: &mut VList<T>) -> i16 {
    let mut count: i16 = 0;
    let mut value = vlist_head(list);
    while value != T::default() {
        count = count.wrapping_add(1);
        value = vlist_next(list);
    }
    count
}

/// The original's `VList_Head_1060_68db`: as `vlist_head`.
pub fn vlist_head_1060_68db<T: Copy + Default>(list: &mut VList<T>) -> T {
    vlist_head(list)
}

/// The original's `VList_Next_1060_68fb`: as `vlist_next`.
pub fn vlist_next_1060_68fb<T: Copy + Default>(list: &mut VList<T>) -> T {
    vlist_next(list)
}

/// The original's `VList_Add_1060_693c`: as `vlist_add`.
pub fn vlist_add_1060_693c<T: Copy + Default>(list: &mut VList<T>, value: T) {
    vlist_add(list, value);
}

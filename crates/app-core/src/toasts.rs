//! One toast at a time (live dx/toast-stack-1125): a document notice that comes while another shows waits in a queue
//! and takes the same slot when that one ends (its ≈5 s, timed by the view from when it shows, or its ✕).
//!
//! A view keeps its one toast slot (`Option<(kind, message)>`, set and cleared as before); [`notice`] puts a
//! document notice there or queues it, and [`ToastQueue::pump`] (from the view's render) brings the next one up once
//! the slot is empty. A view's own message in the slot (a hint) is replaced by a notice, not waited for.

use crate::doc_model::{DocModel, notice_stays_until_closed};
use gpui_kit::*;
use std::collections::VecDeque;
use std::time::Duration;

/// A view's queue and toast slot.
pub type Parts<V, K> = fn(&mut V) -> (&mut ToastQueue<K>, &mut Option<(K, String)>);

/// The notices waiting for a view's slot, first in first out.
pub struct ToastQueue<K> {
    waiting: VecDeque<(K, String)>,
    /// The notice the queue last put in the slot.
    shown: Option<(K, String)>,
    /// Counts the notices put in the slot ([`ToastQueue::turn`]).
    turn: u64,
}

impl<K> Default for ToastQueue<K> {
    fn default() -> Self {
        Self { waiting: VecDeque::new(), shown: None, turn: 0 }
    }
}

impl<K: Clone + PartialEq> ToastQueue<K> {
    /// The waiting notices' messages, next first.
    pub fn messages(&self) -> Vec<&str> {
        self.waiting.iter().map(|(_, m)| m.as_str()).collect()
    }

    /// Puts `new` in `slot`, or behind the notice the slot shows; a repeat of one shown or waiting adds nothing.
    fn push(&mut self, slot: &mut Option<(K, String)>, new: (K, String)) {
        if slot.as_ref() == Some(&new) || self.waiting.contains(&new) {
            return;
        }
        if slot.is_some() && *slot == self.shown {
            self.waiting.push_back(new);
            return;
        }
        self.show(slot, new);
    }

    fn show(&mut self, slot: &mut Option<(K, String)>, new: (K, String)) {
        self.turn += 1;
        self.shown = Some(new.clone());
        *slot = Some(new);
    }

    /// Which notice the slot shows: a timer of an earlier one leaves a later one alone, also with the same text.
    pub fn turn(&self) -> u64 {
        self.turn
    }

    /// Takes the notices saying `msg` out of the slot and the queue.
    fn drop_over(&mut self, slot: &mut Option<(K, String)>, msg: &str) {
        self.waiting.retain(|(_, m)| m != msg);
        if slot.as_ref().is_some_and(|(_, m)| m == msg) {
            *slot = None;
        }
    }

    /// The next waiting notice into the empty slot; whether one came up.
    pub fn pump(&mut self, slot: &mut Option<(K, String)>) -> bool {
        if slot.is_some() {
            return false;
        }
        let Some(next) = self.waiting.pop_front() else { return false };
        self.show(slot, next);
        true
    }
}

/// A document notice for `view`'s toast slot (`parts` gives the queue and the slot).
pub fn notice<V: 'static, K: Clone + PartialEq + 'static>(view: &mut V, parts: Parts<V, K>, new: (K, String), cx: &mut Context<V>) {
    let (queue, slot) = parts(view);
    queue.push(slot, new);
    cx.notify();
}

/// A document notice that is over ([`crate::doc_model::DocEvent::NoticeOver`]): out of `view`'s slot and queue.
pub fn over<V: 'static, K: Clone + PartialEq + 'static>(view: &mut V, parts: Parts<V, K>, msg: &str, cx: &mut Context<V>) {
    let (queue, slot) = parts(view);
    queue.drop_over(slot, msg);
    cx.notify();
}

/// Starts the time of the notice in `view`'s slot: what its link says, else `alone`. When it is up the notice is over
/// in every view of the document.
pub fn time<V: 'static, K: Clone + PartialEq + 'static>(view: &mut V, parts: Parts<V, K>, doc: &Entity<DocModel>, alone: Duration, cx: &mut Context<V>) {
    let (queue, slot) = parts(view);
    let turn = queue.turn();
    let Some((_, msg)) = slot.clone().filter(|(_, m)| !notice_stays_until_closed(m)) else { return };
    let stays = doc.read(cx).notice_link(&msg).map_or(alone, |l| l.stays);
    let doc = doc.downgrade();
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(stays).await;
        let up = this.update(cx, |view, _| {
            let (queue, slot) = parts(view);
            queue.turn() == turn && slot.as_ref().is_some_and(|(_, m)| *m == msg)
        });
        if up.unwrap_or_default() {
            let _ = doc.update(cx, |d, cx| d.end_notice(&msg, cx));
        }
    })
    .detach();
}

/// The slot's bubble, centred; `None` when it shows nothing.
pub fn column(top: Option<AnyElement>) -> Option<Div> {
    column_with_prompt(top, None)
}

/// [`column`] with an open dialog's prompt under the slot's bubble.
pub fn column_with_prompt(top: Option<AnyElement>, prompt: Option<AnyElement>) -> Option<Div> {
    if top.is_none() && prompt.is_none() {
        return None;
    }
    let top = top.map(|t| noshape_ui::message_place(div()).debug_selector(|| "toast-top".into()).child(t));
    let prompt = prompt.map(|p| noshape_ui::message_place(div()).debug_selector(|| "toast-prompt".into()).child(p));
    Some(noshape_ui::message_column(div()).flex().flex_col().items_center().gap(px(noshape_ui::t().space.sm)).children(top).children(prompt))
}

#[cfg(test)]
mod tests {
    use super::ToastQueue;

    /// Live dx/toast-stack-1125: a second notice waits for the first to end and then takes its place; a repeat adds
    /// nothing; a view's own message in the slot is replaced, not waited for.
    #[test]
    fn notices_wait_their_turn_in_one_slot() {
        let mut queue = ToastQueue::default();
        let mut slot = None;
        queue.push(&mut slot, (0, "a".to_string()));
        queue.push(&mut slot, (0, "b".into()));
        queue.push(&mut slot, (1, "c".into()));
        queue.push(&mut slot, (0, "b".into()));
        queue.push(&mut slot, (0, "a".into()));
        assert_eq!((slot.clone().unwrap().1.as_str(), queue.messages()), ("a", vec!["b", "c"]));
        assert!(!queue.pump(&mut slot), "nothing comes up while a shows");
        slot = None;
        assert!(queue.pump(&mut slot));
        assert_eq!((slot.clone().unwrap().1.as_str(), queue.messages()), ("b", vec!["c"]));
        slot = Some((0, "hint".into()));
        queue.push(&mut slot, (0, "d".into()));
        assert_eq!((slot.clone().unwrap().1.as_str(), queue.messages()), ("d", vec!["c"]));
        slot = None;
        assert!(queue.pump(&mut slot));
        assert!(!queue.pump(&mut slot));
        assert_eq!((slot.unwrap().1.as_str(), queue.messages()), ("c", Vec::<&str>::new()));
    }

    /// An export's result takes the place of its "being prepared" notice, ahead of what waits; a waiting notice that
    /// is over never comes up.
    #[test]
    fn a_notice_that_is_over_leaves_the_slot_and_the_queue() {
        let mut queue = ToastQueue::default();
        let mut slot = None;
        queue.push(&mut slot, (0, "preparing".to_string()));
        queue.push(&mut slot, (0, "a".into()));
        queue.push(&mut slot, (0, "b".into()));
        let turn = queue.turn();
        queue.drop_over(&mut slot, "preparing");
        queue.push(&mut slot, (0, "done".into()));
        assert_eq!((slot.clone().unwrap().1.as_str(), queue.messages()), ("done", vec!["a", "b"]));
        assert_ne!(queue.turn(), turn, "a new notice, a new time");
        queue.drop_over(&mut slot, "a");
        slot = None;
        assert!(queue.pump(&mut slot));
        assert_eq!((slot.unwrap().1.as_str(), queue.messages()), ("b", Vec::<&str>::new()));
    }
}

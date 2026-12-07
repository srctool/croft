// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Notifications (FR-9, ADR-48): the list the title bar's center keeps, and how loud each one is.
//! The host decides loudness, never the poster. Kept in memory only.

use std::collections::{HashMap, VecDeque};

use tokio::sync::broadcast;

/// How many are kept; the oldest go first.
pub const KEEP: usize = 200;
/// How many toasts one sprout gets per [`TOAST_WINDOW_MS`]; the rest are only listed.
pub const SPROUT_TOASTS: usize = 3;
pub const TOAST_WINDOW_MS: u64 = 60_000;
const TITLE_CHARS: usize = 100;
const MESSAGE_CHARS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Source {
    Host,
    Sprout(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loudness {
    /// Listed in the center only.
    Quiet,
    /// Also a toast that leaves by itself.
    Toast,
    /// A toast that stays until dismissed.
    Sticky,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub id: u32,
    pub source: Source,
    pub level: Level,
    pub title: Option<String>,
    pub message: String,
    pub loudness: Loudness,
    pub read: bool,
    /// Milliseconds since the Unix epoch.
    pub at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Posted(Notice),
    /// Something was dismissed, cleared or read.
    Changed,
}

pub struct Notifications {
    /// Newest first.
    items: VecDeque<Notice>,
    next: u32,
    toasted: HashMap<Source, VecDeque<u64>>,
    events: broadcast::Sender<Event>,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            items: VecDeque::new(),
            next: 0,
            toasted: HashMap::new(),
            events: broadcast::channel(64).0,
        }
    }
}

fn clip(text: &str, chars: usize) -> String {
    match text.char_indices().nth(chars) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_string(),
    }
}

impl Notifications {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.events.subscribe()
    }

    /// The host's own notices are things that need attention; a sprout earns a toast only for a
    /// warning or an error, can't pin one, and is quietened when it posts many.
    fn loudness(&mut self, source: &Source, level: Level, now: u64) -> Loudness {
        if *source == Source::Host {
            return if level == Level::Error {
                Loudness::Sticky
            } else {
                Loudness::Toast
            };
        }
        if !matches!(level, Level::Warning | Level::Error) {
            return Loudness::Quiet;
        }
        let times = self.toasted.entry(source.clone()).or_default();
        while times
            .front()
            .is_some_and(|t| now.saturating_sub(*t) >= TOAST_WINDOW_MS)
        {
            times.pop_front();
        }
        if times.len() >= SPROUT_TOASTS {
            return Loudness::Quiet;
        }
        times.push_back(now);
        Loudness::Toast
    }

    pub fn post(
        &mut self,
        source: Source,
        level: Level,
        title: Option<&str>,
        message: &str,
        now: u64,
    ) -> Notice {
        let loudness = self.loudness(&source, level, now);
        self.next = self.next.wrapping_add(1);
        let notice = Notice {
            id: self.next,
            source,
            level,
            title: title.map(|t| clip(t, TITLE_CHARS)),
            message: clip(message, MESSAGE_CHARS),
            loudness,
            read: false,
            at: now,
        };
        self.items.push_front(notice.clone());
        self.items.truncate(KEEP);
        // No subscriber is not an error: the center reads the list when it opens.
        let _ = self.events.send(Event::Posted(notice.clone()));
        notice
    }

    /// Newest first.
    pub fn list(&self) -> impl Iterator<Item = &Notice> {
        self.items.iter()
    }

    #[must_use]
    pub fn unread(&self) -> usize {
        self.items.iter().filter(|n| !n.read).count()
    }

    pub fn dismiss(&mut self, id: u32) {
        self.items.retain(|n| n.id != id);
        let _ = self.events.send(Event::Changed);
    }

    pub fn clear(&mut self) {
        self.items.clear();
        let _ = self.events.send(Event::Changed);
    }

    pub fn mark_all_read(&mut self) {
        if self.unread() == 0 {
            return;
        }
        for notice in &mut self.items {
            notice.read = true;
        }
        let _ = self.events.send(Event::Changed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(n: &mut Notifications, source: Source, level: Level, now: u64) -> Loudness {
        n.post(source, level, None, "m", now).loudness
    }

    #[test]
    fn fr9_the_host_decides_how_loud_each_one_is() {
        let sprout = || Source::Sprout("graft".into());
        let mut n = Notifications::new();
        for (source, level, expected) in [
            (Source::Host, Level::Info, Loudness::Toast),
            (Source::Host, Level::Error, Loudness::Sticky),
            (sprout(), Level::Info, Loudness::Quiet),
            (sprout(), Level::Success, Loudness::Quiet),
            (sprout(), Level::Warning, Loudness::Toast),
            (sprout(), Level::Error, Loudness::Toast),
        ] {
            assert_eq!(post(&mut n, source, level, 0), expected);
        }
    }

    #[test]
    fn fr9_a_noisy_sprout_is_listed_without_toasts_for_a_while() {
        let mut n = Notifications::new();
        let noisy = || Source::Sprout("noisy".into());
        for _ in 0..SPROUT_TOASTS {
            assert_eq!(post(&mut n, noisy(), Level::Error, 0), Loudness::Toast);
        }
        assert_eq!(post(&mut n, noisy(), Level::Error, 1), Loudness::Quiet);
        let other = Source::Sprout("other".into());
        assert_eq!(post(&mut n, other, Level::Error, 1), Loudness::Toast);
        assert_eq!(
            post(&mut n, noisy(), Level::Error, TOAST_WINDOW_MS),
            Loudness::Toast
        );
        assert_eq!(n.list().count(), SPROUT_TOASTS + 3);
    }

    #[test]
    fn fr9_the_list_keeps_a_count_until_read_dismissed_or_cleared() {
        let mut n = Notifications::new();
        let mut events = n.subscribe();
        let first = n.post(Source::Host, Level::Info, Some("a"), "one", 1);
        n.post(Source::Host, Level::Info, None, "two", 2);
        assert_eq!(n.unread(), 2);
        assert_eq!(n.list().next().map(|x| x.message.as_str()), Some("two"));
        assert!(matches!(events.try_recv(), Ok(Event::Posted(p)) if p == first));
        n.dismiss(first.id);
        assert_eq!(n.list().count(), 1);
        n.mark_all_read();
        assert_eq!(n.unread(), 0);
        assert_eq!(n.list().count(), 1);
        n.clear();
        assert_eq!(n.list().count(), 0);
    }

    #[test]
    fn fr9_the_list_and_each_text_are_bounded() {
        let mut n = Notifications::new();
        let long = "é".repeat(MESSAGE_CHARS + 5);
        let notice = n.post(Source::Host, Level::Info, None, &long, 0);
        assert_eq!(notice.message.chars().count(), MESSAGE_CHARS + 1);
        for _ in 0..KEEP + 5 {
            n.post(Source::Host, Level::Info, None, "m", 0);
        }
        assert_eq!(n.list().count(), KEEP);
    }
}

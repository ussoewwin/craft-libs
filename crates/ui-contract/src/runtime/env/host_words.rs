//! The words, number format and dates of the installed Host.

use crate::runtime::egui::memory::Service;
use craft_host::Host;
use craft_i18n::{DateFormat, Format};
use craft_i18n::{WordRows, Words};
use egui::Context;
use std::sync::Arc;

/// The words of the installed `Host`, kept until another host is installed (`Host::generation`; `None` without a
/// host) so that the word sets built from them are built once.
#[derive(Default)]
struct HostWords {
    words: Option<(Option<u64>, Arc<Words>)>,
}

/// The catalogs of `host` in its language, English without a host or a catalog.
pub(super) fn host_words(ctx: &Context, host: Option<&Arc<Host>>) -> Arc<Words> {
    let generation = host.map(|host| host.generation());
    Service::<HostWords>::run(ctx, |cached| {
        if let Some((kept, words)) = &cached.words
            && *kept == generation
        {
            return Arc::clone(words);
        }
        let words = Arc::new(host.map_or_else(Words::english, |host| host.words()));
        cached.words = Some((generation, Arc::clone(&words)));
        words
    })
}

/// The number format of `host`'s catalogs, else the system region's with the locale's digits, built
/// once. `craft_i18n::Region` keeps the formatting region apart from the interface language on
/// purpose: an English interface on a Polish machine still writes `2,54 cm`, and `Env::units` parses
/// number input with this same format. A host with catalogs writes both from the catalogs.
pub(super) fn host_format(ctx: &Context, host: Option<&Arc<Host>>) -> Arc<Format> {
    if let Some(i18n) = host.and_then(|host| host.i18n_shared()) {
        return i18n.format();
    }
    #[derive(Default)]
    struct System(Option<Arc<Format>>);
    Service::<System>::of(ctx)
        .with(|system| Arc::clone(system.0.get_or_insert_with(|| Arc::new(Format::new(&craft_i18n::Region::system(), craft_i18n::Digits::Locale)))))
}

/// The date format of `host`'s catalogs, else the system region's, built once: the same reason as the
/// numbers (`host_format`), and the same contract - the format follows the region, not the interface
/// language, so a trial that reads weekday names must ask the format for them rather than assume
/// English.
#[derive(Default)]
struct SystemDates(Option<Arc<DateFormat>>);

/// Overrides the fallback date format (used when no `Host` provides catalogs) for a test context.
#[cfg(feature = "testing")]
pub(crate) fn set_test_dates(ctx: &Context, dates: Arc<DateFormat>) {
    Service::<SystemDates>::of(ctx).with(|system| system.0 = Some(dates));
}

pub(super) fn host_dates(ctx: &Context, host: Option<&Arc<Host>>) -> Arc<DateFormat> {
    if let Some(i18n) = host.and_then(|host| host.i18n_shared()) {
        return i18n.dates();
    }
    Service::<SystemDates>::of(ctx).with(|system| Arc::clone(system.0.get_or_insert_with(|| Arc::new(DateFormat::new(&craft_i18n::Region::system())))))
}

/// `words` with `rows` over them, built once per (inherited words, rows): a clone of a `Words` starts with an
/// empty set cache, so a fresh overlay each pass would rebuild every word set each frame.
pub(super) fn overlaid_words(ctx: &Context, words: &Arc<Words>, rows: WordRows) -> Arc<Words> {
    /// Overlays kept before the oldest goes.
    const KEPT: usize = 16;
    struct Entry {
        inherited: std::sync::Weak<Words>,
        rows: WordRows,
        words: Arc<Words>,
    }
    #[derive(Default)]
    struct Overlays(Vec<Entry>);
    Service::<Overlays>::run(ctx, |cache| {
        cache.0.retain(|entry| entry.inherited.strong_count() > 0);
        let inherited = Arc::downgrade(words);
        if let Some(entry) = cache.0.iter().find(|entry| std::sync::Weak::ptr_eq(&entry.inherited, &inherited) && entry.rows == rows) {
            return Arc::clone(&entry.words);
        }
        let overlaid = Arc::new(words.overlay(&rows));
        if cache.0.len() == KEPT {
            cache.0.remove(0);
        }
        cache.0.push(Entry { inherited, rows, words: Arc::clone(&overlaid) });
        overlaid
    })
}

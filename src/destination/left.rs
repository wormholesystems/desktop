//! What a search was left at when its dialog was closed, so that the same shortcut goes on
//! from there. Kept while the app runs, one for each shortcut.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use gpui_kit::{Context, Image, Window};

use crate::fits::Fit;
use crate::killboard::{Board, Page, Part};

use super::board::Preview;
use super::target::Target;
use super::{Choice, DestinationDialog, FITTING_ICON, Start, WRECK_ICON};

/// How the dialog was closed.
pub(crate) enum Closed {
    /// With somewhere to fly to: that search is over.
    Chosen(Box<Choice>),
    /// With nothing chosen, or a page opened: there may be more to look for.
    Left(Option<Box<Left>>),
}

/// A search to go on with.
pub(crate) struct Left {
    text: String,
    board: Option<Board>,
    /// The row that was selected.
    row: Option<Target>,
    preview: Option<Preview>,
    /// What was found for the name typed, and on which map: its aliases are names too.
    answer: Option<(Part, Vec<Page>)>,
    map_id: Option<i64>,
    /// The pictures of all of it, and no others: they would only pile up.
    pictures: HashMap<String, Option<Arc<Image>>>,
}

/// The searches left, by the shortcut that goes on with them.
#[derive(Default)]
pub(crate) struct Searches {
    places: Option<Box<Left>>,
    zkill: Option<Box<Left>>,
    fits: Option<Box<Left>>,
}

impl Searches {
    /// What to go on with. A pilot read off the screen is a new search.
    pub(crate) fn take(&mut self, start: &Start) -> Option<Box<Left>> {
        match start {
            Start::Seen(_) => None,
            _ => self.of(start).take(),
        }
    }

    pub(crate) fn keep(&mut self, start: &Start, left: Option<Box<Left>>) {
        *self.of(start) = left;
    }

    /// One read off the screen is gone on with by the zKillboard shortcut.
    fn of(&mut self, start: &Start) -> &mut Option<Box<Left>> {
        match start {
            Start::Places => &mut self.places,
            Start::Zkill | Start::Seen(_) => &mut self.zkill,
            Start::Fits => &mut self.fits,
        }
    }
}

impl DestinationDialog {
    /// What there is to go on with, `None` when nothing was typed or picked.
    pub(super) fn leave(&mut self, text: String) -> Option<Box<Left>> {
        let picked = self
            .board
            .as_ref()
            .is_some_and(|board| !board.pills.is_empty() || board.open.is_some());
        if text.trim().is_empty() && !picked {
            return None;
        }
        let answer = self.asked_for.take().and_then(|part| {
            let pages = self.answers.remove(&part)?;
            Some((part, pages))
        });
        let shown = self.hits.iter().filter_map(Target::picture);
        let shown = shown.chain(self.hits.iter().filter_map(Target::logo));
        let pages = self.board.iter().flat_map(Board::pages);
        let shown = shown.chain(pages.filter_map(Page::picture));
        let fits = self.preview.iter().flat_map(Preview::fits);
        let wanted: HashSet<String> = shown
            .map(|(url, _)| url)
            .chain(fits.flat_map(Fit::pictures))
            .chain([WRECK_ICON, FITTING_ICON].map(String::from))
            .collect();
        // One still on its way is asked for again.
        self.pictures
            .retain(|url, picture| picture.is_some() && wanted.contains(url));
        Some(Box::new(Left {
            text,
            row: self.hit().and_then(|at| self.hits.get(at).cloned()),
            board: self.board.take(),
            preview: self.preview.take(),
            answer,
            map_id: self.map_id,
            pictures: std::mem::take(&mut self.pictures),
        }))
    }

    /// Go on with a search. What was typed is selected, so typing starts another name.
    pub(super) fn go_on(&mut self, left: Left, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.board = left.board;
        self.pictures = left.pictures;
        self.back_to = left.row;
        if left.map_id == self.map_id {
            self.answers.extend(left.answer);
        }
        let pages = self.board.iter().flat_map(Board::pages);
        let pictures = pages.filter_map(Page::picture).collect();
        self.fetch(pictures, cx);
        self.set_text(&left.text, window, cx);
        self.input
            .update(cx, |input, cx| input.select_all(window, cx));
        self.search(window, cx);
        match left.preview {
            Some(preview) if preview.is_answered() => {
                self.preview = Some(preview);
                self.fetch_fit_pictures(cx);
            }
            // Closed before zKillboard answered, or when it did not.
            Some(_) => self.show_fits(window, cx),
            None => {}
        }
    }

    /// Select the row that was selected when the search was left, once it is listed.
    pub(super) fn turn_back(&mut self) {
        let row = self.back_to.as_ref();
        let at = row.and_then(|row| self.hits.iter().position(|hit| hit == row));
        if let Some(at) = at {
            self.selected = at + self.suggested.len();
        }
    }
}

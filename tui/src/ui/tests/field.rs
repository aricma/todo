use behave::prelude::*;
use ratatui::layout::Rect;

use crate::state::prompt::Prompt;
use crate::ui::field;

behave! {
    "a field being typed into" {
        "a space typed at the end is drawn, not trimmed away" {
            let mut prompt = Prompt::new("");
            for character in "pay rent ".chars() {
                prompt.insert(character);
            }
            let rows = field::rows(prompt.text(), 40);
            expect!(rows[0].clone()).to_end_with("rent ")?;
        }

        "the caret sits after the letters, and after the space" {
            let mut prompt = Prompt::new("");
            for character in "ab ".chars() {
                prompt.insert(character);
            }
            let area = Rect::new(0, 0, 40, 5);
            // one column of padding and a two column prefix in front of the text
            let (x, y) = field::caret(area, 0, prompt.text(), prompt.cursor(), 40, 3);
            expect!(x).to_equal(6)?;
            expect!(y).to_equal(0)?;
        }

        "a caret that runs off the row wraps to the next one" {
            let mut prompt = Prompt::new("");
            for character in "abcdefghij".chars() {
                prompt.insert(character);
            }
            let area = Rect::new(0, 0, 8, 5);
            let (x, y) = field::caret(area, 0, prompt.text(), prompt.cursor(), 8, 0);
            expect!(x).to_equal(2)?;
            expect!(y).to_equal(1)?;
        }

        "a caret at the end of a full row steps onto the next one" {
            let mut prompt = Prompt::new("");
            for character in "abcdefgh".chars() {
                prompt.insert(character);
            }
            let area = Rect::new(0, 0, 8, 5);
            let (x, y) = field::caret(area, 0, prompt.text(), prompt.cursor(), 8, 0);
            expect!(x).to_equal(0)?;
            expect!(y).to_equal(1)?;
        }

        "a space typed at the edge is drawn on the row the caret moves to" {
            let mut prompt = Prompt::new("");
            for character in "abcdefgh".chars() {
                prompt.insert(character);
            }
            prompt.insert(' ');
            let area = Rect::new(0, 0, 8, 5);
            // the space goes to the row below and the caret follows it there
            expect!(field::rows(prompt.text(), 8).len()).to_equal(2)?;
            let (x, y) = field::caret(area, 0, prompt.text(), prompt.cursor(), 8, 0);
            expect!(x).to_equal(1)?;
            expect!(y).to_equal(1)?;
        }

        "a row that is not full keeps the caret beside the last letter" {
            let mut prompt = Prompt::new("");
            for character in "abc".chars() {
                prompt.insert(character);
            }
            let area = Rect::new(0, 0, 8, 5);
            let (x, y) = field::caret(area, 0, prompt.text(), prompt.cursor(), 8, 0);
            expect!(x).to_equal(3)?;
            expect!(y).to_equal(0)?;
        }
    }
}

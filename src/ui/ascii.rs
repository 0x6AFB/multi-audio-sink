use ratatui::buffer::Buffer;

use unicode_width::UnicodeWidthStr;

pub fn convert(buffer: &mut Buffer) {
    let width = usize::from(buffer.area.width);
    for row in buffer.content.chunks_mut(width.max(1)) {
        for x in 0..row.len() {
            let symbol = row[x].symbol();
            if symbol.is_ascii() || symbol.starts_with(is_border) {
                continue;
            }
            let wide = symbol.width() == 2;
            let ch = fallback(symbol.chars().next().unwrap());
            row[x].set_char(ch);
            // Ratatui resets the hidden half of wide glyphs to terminal defaults.
            // Once exposed, that blank needs the icon's background and modifiers.
            if wide && x + 1 < row.len() && row[x + 1].symbol() == " " {
                let style = row[x].style();
                row[x + 1].set_style(style);
            }
        }
    }
}

fn is_border(ch: char) -> bool {
    matches!(
        ch,
        '─' | '│' | '╭' | '╮' | '╰' | '╯' | '═' | '║' | '╔' | '╗' | '╚' | '╝'
    )
}

pub fn text(input: &str) -> String {
    input.chars().map(fallback).collect()
}

fn fallback(ch: char) -> char {
    match ch {
        c if c.is_ascii() => c,
        '─' | '━' | '—' | '–' => '-',
        '│' | '┃' | '⏸' => '|',
        '┌'..='╋' | '╭'..='╰' | '⊕' | '🔀' => '+',
        '★' | '•' => '*',
        '▶' | '▸' | '→' | '↳' => '>',
        '↓' => 'v',
        '↑' => '^',
        '█' | '⌨' => '#',
        '░' | '…' | '·' => '.',
        '✓' => 'x',
        '✗' => 'X',
        '⚠' | '⚡' => '!',
        'ℹ' => 'i',
        '🔇' => 'M',
        '🔊' => 'S',
        '🎧' | '⌘' => 'B',
        '💻' => 'V',
        '💤' => 'z',
        '🎵' => '~',
        '📡' => '@',
        '🔍' => '/',
        '📝' | '📋' => '=',
        '⚙' => '%',
        '👁' => 'o',
        '⣾' | '⡿' => '|',
        '⣽' | '⣟' => '/',
        '⣻' | '⣯' => '-',
        '⢿' | '⣷' => '\\',
        _ => '?',
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        app::{App, Screen},
        audio::backend::AudioBackend,
    };
    use ratatui::{backend::TestBackend, Terminal};

    #[test]
    fn symbols() {
        assert_eq!(text("╭─│★⊕🔇█░↑↓é"), "+-|*+M#.^v?");
    }

    #[test]
    fn wide_icon_keeps_background_and_borders() {
        use ratatui::{
            layout::Rect,
            style::{Color, Style},
        };
        let mut buf = Buffer::empty(Rect::new(0, 0, 6, 1));
        buf.set_string(0, 0, "╭🔊A═╗", Style::default().bg(Color::Blue));
        convert(&mut buf);
        assert_eq!(
            buf.content.iter().map(|c| c.symbol()).collect::<String>(),
            "╭S A═╗"
        );
        assert_eq!(buf[(2, 0)].bg, Color::Blue);
    }

    #[test]
    fn ascii_is_optional() {
        let mut app = App::new(AudioBackend::new());
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
        for screen in [
            Screen::Home,
            Screen::Devices,
            Screen::Streams,
            Screen::Combine,
            Screen::Help,
        ] {
            app.screen = screen;
            for ascii in [false, true] {
                let frame = terminal
                    .draw(|f| crate::ui::render(f, &app, 0, ascii))
                    .unwrap();
                assert_eq!(
                    frame
                        .buffer
                        .content
                        .iter()
                        .all(|c| c.symbol().is_ascii() || c.symbol().starts_with(is_border)),
                    ascii
                );
            }
        }
    }
}

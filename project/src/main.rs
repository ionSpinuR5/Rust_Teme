use std::env;
use std::fs;
use std::io::{self, Read};

fn main() {
    match run() {
        Ok(()) => {}
        Err(error) => {
            eprintln!("markdown-to-html: {error}");
            std::process::exit(1);
        }
    }
}

fn run() -> Result<(), io::Error> {
    let args: Vec<String> = env::args().collect();

    if args.len() == 2 && args[1] == "--help" {
        println!("Utilizare: markdown-to-html [FILE]");
        println!("Citește din FILE sau din standard input dacă FILE lipsește.");
        println!("Sintaxă acceptată:");
        println!("  Headings: # Titlu, ## Titlu, ... ###### Titlu");
        println!("  Bold: **text** sau __text__");
        println!("  Italic: *text* sau _text_");

        return Ok(());
    }

    if args.len() > 2 {
        let error = io::Error::new(
            io::ErrorKind::InvalidInput,
            "Prea multe argumente. Specifică un singur fișier sau folosește --help",
        );
        return Err(error);
    }

    let markdown = if args.len() == 2 {
        fs::read_to_string(&args[1])?
    } else {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;
        input
    };
    let html = convert(&markdown);
    print!("{html}");
    Ok(())
}

fn convert(markdown: &str) -> String {
    let mut html = String::new();
    let mut paragraph = String::new();

    for line in markdown.lines() {
        let line = line.trim();

        if line.is_empty() {
            close_paragraph(&mut paragraph, &mut html);
        } else {
            let heading_level = count_heading_marks(line);

            if heading_level > 0 && heading_level <= 6 && line[heading_level..].starts_with(' ') {
                close_paragraph(&mut paragraph, &mut html);
                let heading_text = line[heading_level..].trim();
                html.push_str(&format!("<h{heading_level}>"));
                html.push_str(&render_inline(heading_text));
                html.push_str(&format!("</h{heading_level}>\n"));
            } else {
                if !paragraph.is_empty() {
                    paragraph.push('\n');
                }
                paragraph.push_str(line);
            }
        }
    }

    close_paragraph(&mut paragraph, &mut html);
    html
}

fn count_heading_marks(line: &str) -> usize {
    let mut count = 0;

    for character in line.chars() {
        if character == '#' {
            count += 1;
        } else {
            break;
        }
    }

    count
}

fn close_paragraph(paragraph: &mut String, html: &mut String) {
    if !paragraph.is_empty() {
        html.push_str("<p>");
        html.push_str(&render_inline(paragraph));
        html.push_str("</p>\n");
        paragraph.clear();
    }
}

fn render_inline(text: &str) -> String {
    let mut html = String::new();
    let mut position = 0;

    while position < text.len() {
        let remaining = &text[position..];

        if remaining.starts_with("**") {
            position = add_formatted_text(text, position, "**", "strong", &mut html);
        } else if remaining.starts_with("__") {
            position = add_formatted_text(text, position, "__", "strong", &mut html);
        } else if remaining.starts_with('*') {
            position = add_formatted_text(text, position, "*", "em", &mut html);
        } else if remaining.starts_with('_') {
            position = add_formatted_text(text, position, "_", "em", &mut html);
        } else {
            let character = remaining.chars().next().unwrap_or('\0');
            html.push(character);
            position += character.len_utf8();
        }
    }

    html
}

fn add_formatted_text(
    text: &str,
    position: usize,
    marker: &str,
    tag: &str,
    html: &mut String,
) -> usize {
    let content_start = position + marker.len();

    if let Some(end_offset) = text[content_start..].find(marker) {
        let content_end = content_start + end_offset;

        if content_end > content_start {
            html.push('<');
            html.push_str(tag);
            html.push('>');
            html.push_str(&text[content_start..content_end]);
            html.push_str("</");
            html.push_str(tag);
            html.push('>');
            return content_end + marker.len();
        }
    }

    let first_marker_character = marker.chars().next().unwrap_or('\0');
    html.push(first_marker_character);
    position + first_marker_character.len_utf8()
}

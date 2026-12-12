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
        println!("  Liste: * element (cu indentare pentru subliste)");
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
    let lines: Vec<&str> = markdown.lines().collect();
    let mut line_index = 0;

    while line_index < lines.len() {
        let original_line = lines[line_index];
        let line = original_line.trim();

        if line.is_empty() {
            close_paragraph(&mut paragraph, &mut html);
            line_index += 1;
        } else if let Some((indentation, _)) = list_item(original_line) {
            close_paragraph(&mut paragraph, &mut html);
            render_list(&lines, &mut line_index, indentation, &mut html);
        } else {
            let heading_level = count_heading_marks(line);

            if heading_level > 0 && heading_level <= 6 && line[heading_level..].starts_with(' ') {
                close_paragraph(&mut paragraph, &mut html);
                let heading_text = line[heading_level..].trim();
                html.push_str(&format!("<h{heading_level}>"));
                html.push_str(&render_inline(heading_text));
                html.push_str(&format!("</h{heading_level}>\n"));
                line_index += 1;
            } else {
                if !paragraph.is_empty() {
                    paragraph.push('\n');
                }
                paragraph.push_str(line);
                line_index += 1;
            }
        }
    }

    close_paragraph(&mut paragraph, &mut html);
    html
}

fn list_item(line: &str) -> Option<(usize, &str)> {
    let line_without_indent = line.trim_start();
    let indentation = line.len() - line_without_indent.len();

    line_without_indent
        .strip_prefix("* ")
        .map(|item_text| (indentation, item_text))
}

fn render_list(lines: &[&str], line_index: &mut usize, indentation: usize, html: &mut String) {
    html.push_str("<ul>\n");

    while *line_index < lines.len() {
        let (item_indentation, item_text) = match list_item(lines[*line_index]) {
            Some(item) => item,
            None => break,
        };

        if item_indentation != indentation {
            break;
        }

        html.push_str("<li>");
        html.push_str(&render_inline(item_text));
        *line_index += 1;

        let nested_indentation = if *line_index < lines.len() {
            match list_item(lines[*line_index]) {
                Some((nested_indentation, _)) if nested_indentation > indentation => {
                    Some(nested_indentation)
                }
                _ => None,
            }
        } else {
            None
        };

        if let Some(nested_indentation) = nested_indentation {
            html.push('\n');
            render_list(lines, line_index, nested_indentation, html);
        }

        html.push_str("</li>\n");
    }

    html.push_str("</ul>\n");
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

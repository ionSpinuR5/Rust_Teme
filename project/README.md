# Markdown to HTML Converter

Un converter Markdown de bază, cu interfață command-line, scris în Rust 2024 edition. Recunoaște titluri de la nivelul 1 (`#`) până la nivelul 6 (`######`), text **bold** (`**text**` sau `__text__`), text *italic* (`*text*` sau `_text_`) și paragrafe separate prin linii goale.
Titlurile au nevoie de spațiu dupa (`#`) .

## Usage

Pentru a converti un fișier:

cargo run -- input.md

Pentru a afișa comenzile disponibile:

cargo run -- --help

Pentru a furniza text Markdown prin standard input:

printf '# Salut\n\nAcesta este **bold** și *italic*.' | cargo run

HTML-ul este afișat la standard output. Erorile sunt afișate la standard error, iar programul se încheie cu un exit code care indică eșecul.

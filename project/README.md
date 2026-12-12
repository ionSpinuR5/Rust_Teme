# Markdown to HTML Converter

Un converter Markdown de bază, cu interfață command-line, scris în Rust 2024 edition. Recunoaște headings de la nivelul 1 (`#`) până la nivelul 6 (`######`), text **bold** (`**text**` sau `__text__`), text *italic* (`*text*` sau `_text_`), paragrafe separate prin linii goale și liste imbricate cu marcatorul `*`.

Headings au nevoie de un spațiu după marcator, de exemplu `# Titlu`. Pentru subliste se lasă două spații înaintea fiecărui nivel copil:

* unu
  * doi
    * trei
  * patru
* cinci

## Usage

Rulează comenzile din directorul `project`.

Pentru a converti un fișier și a salva rezultatul HTML:

cargo run -- exemplu.md > rezultat.html

Pentru a afișa instrucțiunile de utilizare:

cargo run -- --help

Poți furniza text Markdown prin standard input:

printf '# Salut\n\nAcesta este **bold** și *italic*.' | cargo run > rezultat.html

HTML-ul este afișat la standard output. Erorile sunt afișate la standard error, iar programul se încheie cu un exit code care indică eșecul.

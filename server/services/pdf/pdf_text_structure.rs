// services/pdf/pdf_text_structure.rs - rebuild a page's structure from where
// its glyphs sit.
//
// `pdf_text_extract` lays glyphs out into lines and keeps nothing but the
// characters, which is all the vision instruction ever needed: on a page that
// also gets a visual reading, the model supplies the structure. On a page whose
// vision call is skipped there is no model in the loop, so the structure has to
// come out of the file. Measured on `BS_8298-2.md`, split by reading block:
//
//   vision reading (20 pages)     100 table lines   15 headings
//   text only, vision skipped (58)   0 table lines    0 headings
//
// Every table and every heading in that document came from a vision reply.
// 34 of the 58 skipped pages name a `Table` or a `Figure` in their own text.
//
// The information is there before the layout pass throws it away. A table row
// is a set of text runs separated by column-sized gaps, and the gaps line up
// from row to row; a heading is a line set in a larger size than the body. Once
// `layout` has joined those runs into one string, both facts are gone: the
// header of the table on page 20 of BS_8298-2 arrives as
//
//   Source of movement Type of structure
//    Steel framed Concrete Concrete and Fired clay
//
// where the column boundaries existed only as glyph x positions. No amount of
// string work recovers them, and asking a model to try is the digit-corruption
// risk that `pdf_text_extract` exists to remove.
//
// So this module reads the geometry, not the string, and inserts only markdown
// punctuation: `#`, `|`, `---`, and `- ` for a bullet. Every alphanumeric
// character of the page survives in the order the file wrote it, which is what
// `the_markup_never_changes_a_character` pins.

/// One stretch of a line that the document separated from the next by a
/// column-sized gap, with the x range it occupies.
///
/// The gap that starts a cell is much wider than the gap that becomes a space
/// (`WORD_GAP_RATIO` in `pdf_text_extract`), so a cell boundary is always also
/// a word boundary and the two never disagree about a character.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// x of the first glyph, along the line's baseline.
    pub start: f64,
    /// x just past the last glyph's advance.
    pub end: f64,
    pub text: String,
}

/// One laid-out line, with the geometry that decides what kind of line it is.
#[derive(Debug, Clone, PartialEq)]
pub struct LaidOutLine {
    pub text: String,
    /// The font size carrying most of the line's characters. A stray page
    /// number on a heading's baseline does not demote the heading.
    pub font_size: f64,
    /// A visibly blank gap separated this line from the one above it.
    pub blank_before: bool,
    pub cells: Vec<Cell>,
}

/// A line this many times the body size, or larger, is set as a heading.
const HEADING_SIZE_RATIO: f64 = 1.05;

/// A heading at this multiple of the body size or above is a chapter-level
/// heading; anything smaller is a section heading.
const CHAPTER_SIZE_RATIO: f64 = 1.5;

/// Longest line still read as a heading. A heading is a label, not a sentence,
/// and a long line set slightly large is a lead-in paragraph.
const HEADING_MAX_CHARS: usize = 120;

/// Shortest final word of a line that ends a sentence. `Annex A.` is a label
/// with a trailing initialism; `Royal Charter.` is a sentence's last word.
const SENTENCE_LAST_WORD_MIN_CHARS: usize = 4;

/// Along-axis gap, as a multiple of the font size, that separates two headings
/// sharing a baseline rather than two words of one heading. A column gutter is
/// most of a line wide; a stretched word gap is not.
const HEADING_COLUMN_GUTTER: f64 = 8.0;

/// Most cells a table group may hold before it is read as prose.
///
/// A real table row has a handful of columns, so even a wide schedule stays
/// two orders under this. A degenerate text layer - a line whose glyphs each
/// became their own cell because the file's advances collapsed - trips the cap
/// and falls back to plain text instead of paying for column clustering.
const TABLE_MAX_CELLS: usize = 400;

/// Two cell starts are the same column when their x positions differ by less
/// than this, as a fraction of the row's font size.
const COLUMN_TOLERANCE: f64 = 0.6;

/// Fewest rows before a group of aligned cells is read as a table.
const TABLE_MIN_ROWS: usize = 2;

/// A column must start a cell in at least this many rows. One row using an x
/// position makes it a word gap; a column repeats.
const TABLE_MIN_COLUMN_ROWS: usize = 2;

/// Bullet glyphs a text layer uses in place of a markdown list marker.
const BULLETS: [char; 7] = ['•', '·', '●', '○', '▪', '◦', '‣'];

/// The body size across a whole document.
///
/// One page can contain more small table and note text than body copy. Using
/// that page alone would promote every ordinary paragraph to a heading.
pub fn document_body_font_size(pages: &[Vec<LaidOutLine>]) -> f64 {
    body_font_size(pages.iter().flatten())
}

/// Render a page against a body size established by its document.
///
/// With no heading, table or list, the original visual lines and their blank
/// boundaries remain. Structure adds markup; it does not rewrite the text.
pub fn markdown_with_body(lines: &[LaidOutLine], body: f64) -> String {
    // Count non-empty cells once. Re-trimming every cell on every table probe
    // was a quadratic burn on degenerate text layers.
    let cell_counts: Vec<usize> = lines
        .iter()
        .map(|line| {
            line.cells
                .iter()
                .filter(|cell| !cell.text.trim().is_empty())
                .count()
        })
        .collect();
    let mut out = String::new();
    let mut index = 0;

    while index < lines.len() {
        let text = lines[index].text.trim();
        if !has_visible_text(text) {
            index += 1;
            continue;
        }

        // Cover decoration: a run of bullet glyphs with no words is neither a
        // list nor a heading, and the cover's large font would promote it.
        if is_bullet_decoration(text) {
            index += 1;
            continue;
        }

        // A large heading keeps its page number when a document puts both on
        // one baseline. Same-size contents entries become list items below.
        if let Some(level) = heading_level(&lines[index], body) {
            let marker = "#".repeat(level);
            match heading_columns(&lines[index]) {
                Some(headings) => {
                    for heading in headings {
                        push_blank(&mut out);
                        out.push_str(&marker);
                        out.push(' ');
                        out.push_str(&escape_prose(heading));
                        out.push('\n');
                    }
                }
                None => {
                    push_blank(&mut out);
                    out.push_str(&marker);
                    out.push(' ');
                    out.push_str(&escape_prose(text));
                    out.push('\n');
                }
            }
            index += 1;
            continue;
        }

        if contents_entry(&lines[index]).is_some() {
            push_blank(&mut out);
            while index < lines.len() && contents_entry(&lines[index]).is_some() {
                out.push_str("- ");
                out.push_str(&escape_prose(lines[index].text.trim()));
                out.push('\n');
                index += 1;
            }
            continue;
        }

        if cell_counts[index] >= TABLE_MIN_ROWS
            && let Some((rows, end)) = table_at(lines, &cell_counts, index)
        {
            push_blank(&mut out);
            push_table(&mut out, &rows);
            index = end;
            continue;
        }

        if is_caption(text) {
            push_blank(&mut out);
            out.push_str("**");
            out.push_str(&escape_prose(text));
            out.push_str("**\n");
            index += 1;
            continue;
        }

        if let Some(note) = note_start(text) {
            push_blank(&mut out);
            out.push_str("> **");
            out.push_str(note.0);
            out.push_str("**");
            if !note.1.is_empty() {
                out.push(' ');
                out.push_str(note.1);
            }
            out.push('\n');
            index += 1;
            while index < lines.len()
                && !lines[index].blank_before
                && !starts_new_block(lines, &cell_counts, index, body)
            {
                out.push_str("> ");
                out.push_str(&escape_prose(lines[index].text.trim()));
                out.push('\n');
                index += 1;
            }
            continue;
        }

        // A line carrying two or more populated cells is a table row. When
        // `table_at` declines it, the row falls to prose, never to a bullet:
        // its first cell can be a footnote reference like `G)`, which
        // `list_item` would otherwise turn into markup the page never had.
        if cell_counts[index] < TABLE_MIN_ROWS && list_item(text).is_some() {
            push_blank(&mut out);
            while index < lines.len() {
                let Some(item) = list_item(lines[index].text.trim()) else {
                    break;
                };
                let item_start = line_start(&lines[index]);
                out.push_str(&item);
                out.push('\n');
                index += 1;
                while index < lines.len()
                    && continues_list_item(lines, &cell_counts, index, item_start, body)
                {
                    out.push_str("  ");
                    out.push_str(&escape_prose(lines[index].text.trim()));
                    out.push('\n');
                    index += 1;
                }
            }
            continue;
        }

        // A prose run stops before the next block. Its first line is emitted
        // unconditionally: its `blank_before` belongs to the boundary we just
        // wrote, and testing it again would leave `index` stuck forever.
        let start = index;
        push_blank(&mut out);
        while index < lines.len() {
            let line = &lines[index];
            if line.text.trim().is_empty() {
                index += 1;
                continue;
            }
            if index > start && starts_new_block(lines, &cell_counts, index, body) {
                break;
            }
            out.push_str(&escape_prose(line.text.trim()));
            out.push('\n');
            index += 1;
        }
    }

    out.trim_end().to_string()
}

/// Whether this line opens a block instead of continuing a paragraph, list,
/// contents entry or note.
fn starts_new_block(lines: &[LaidOutLine], cell_counts: &[usize], index: usize, body: f64) -> bool {
    let line = &lines[index];
    let text = line.text.trim();
    line.blank_before
        || heading_level(line, body).is_some()
        || contents_entry(line).is_some()
        || is_caption(text)
        || note_start(text).is_some()
        || (cell_counts[index] < TABLE_MIN_ROWS && list_item(text).is_some())
        || (cell_counts[index] >= TABLE_MIN_ROWS && table_at(lines, cell_counts, index).is_some())
}

/// The left edge of a line's first non-empty cell.
fn line_start(line: &LaidOutLine) -> Option<f64> {
    line.cells
        .iter()
        .find(|cell| !cell.text.trim().is_empty())
        .map(|cell| cell.start)
}

/// A wrapped list line is indented beyond its marker. An outdented line after
/// the last item is ordinary prose, even when the PDF left no blank boundary.
fn continues_list_item(
    lines: &[LaidOutLine],
    cell_counts: &[usize],
    index: usize,
    item_start: Option<f64>,
    body: f64,
) -> bool {
    let Some(item_start) = item_start else {
        return false;
    };
    let Some(continuation_start) = line_start(&lines[index]) else {
        return false;
    };
    continuation_start > item_start + 1.0
        && !lines[index].blank_before
        && !starts_new_block(lines, cell_counts, index, body)
}

/// A contents row has a section, figure or table label in one cell and a
/// printed page number in a later cell. Keeping it out of the table detector
/// prevents different indentation levels from becoming empty table columns.
fn contents_entry(line: &LaidOutLine) -> Option<()> {
    let cells: Vec<&Cell> = line
        .cells
        .iter()
        .filter(|cell| !cell.text.trim().is_empty())
        .collect();
    if cells.len() < 2 || !is_page_number(cells.last()?.text.trim()) {
        return None;
    }
    let text = line.text.trim();
    let first = text.split_whitespace().next()?;
    let numbered_clause = first.chars().next()?.is_ascii_digit()
        && first
            .chars()
            .all(|character| character.is_ascii_digit() || character == '.');
    let labelled = [
        "Figure",
        "Table",
        "Annex",
        "Foreword",
        "Bibliography",
        "Index",
    ]
    .iter()
    .any(|label| text.starts_with(label));
    ((numbered_clause || labelled) && text.chars().any(char::is_alphabetic)).then_some(())
}

fn is_page_number(text: &str) -> bool {
    !text.is_empty()
        && (text.chars().all(|character| character.is_ascii_digit())
            || text
                .chars()
                .all(|character| matches!(character, 'i' | 'v' | 'x' | 'l' | 'c' | 'd' | 'm')))
}

/// Figure and table captions use a number followed by a visible separator.
/// A sentence such as `Figure 7 shows...` stays ordinary prose.
fn is_caption(text: &str) -> bool {
    ["Figure", "Table"].iter().any(|label| {
        let Some(rest) = text.strip_prefix(label) else {
            return false;
        };
        let rest = rest.trim_start();
        let number_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let number = &rest[..number_end];
        !number.is_empty()
            && number.chars().any(|character| character.is_ascii_digit())
            && number
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '.')
            && rest[number_end..]
                .trim_start()
                .chars()
                .next()
                .is_some_and(|character| matches!(character, '-' | '–' | '—' | ':'))
    })
}

/// The note label and its remaining first-line text.
fn note_start(text: &str) -> Option<(&str, &str)> {
    let rest = text.strip_prefix("NOTE")?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let rest = rest.trim_start();
    let number_end = rest
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(rest.len());
    if number_end > 0 {
        let body = &rest[number_end..];
        let number_start = text.len() - rest.len();
        return Some((&text[..number_start + number_end], body.trim_start()));
    }
    Some(("NOTE", rest))
}

/// The table that starts at `index`, rendered into columns, and the index just
/// past its last multi-cell row.
///
/// A blank line ends the candidate block. Single-cell lines inside it remain
/// in the table when later rows prove the columns: wrapped cells often have
/// only one populated column on a continuation line. At least two multi-cell
/// rows and two repeated column starts are required, so an ordinary paragraph
/// with a wide word gap does not become a table.
fn table_at(
    lines: &[LaidOutLine],
    cell_counts: &[usize],
    index: usize,
) -> Option<(Vec<Vec<String>>, usize)> {
    let mut block_end = index;
    let mut last_multi_cell = index;
    let mut multi_cell_rows = 0usize;
    let mut cells = 0usize;
    while block_end < lines.len() && (block_end == index || !lines[block_end].blank_before) {
        cells += cell_counts[block_end];
        if cells > TABLE_MAX_CELLS {
            return None;
        }
        if cell_counts[block_end] >= TABLE_MIN_ROWS {
            // Formulas and other absolutely positioned text can contain many
            // large gaps without being a table. Their cells overlap or arrive
            // out of x order. Reordering those cells would corrupt the text.
            if !cells_are_in_reading_order(&lines[block_end]) {
                return None;
            }
            multi_cell_rows += 1;
            last_multi_cell = block_end;
        }
        block_end += 1;
    }
    if multi_cell_rows < TABLE_MIN_ROWS {
        return None;
    }

    let end = last_multi_cell + 1;
    let rows = &lines[index..end];
    let tolerance = COLUMN_TOLERANCE * rows[0].font_size;
    if columns(rows, tolerance, TABLE_MIN_COLUMN_ROWS).len() < 2 {
        return None;
    }

    // Detection uses repeated starts, but rendering uses every start. A cell
    // that occurs in only one row is still document text and must not vanish.
    let columns = columns(rows, tolerance, 1);
    let rendered = rows
        .iter()
        .map(|row| {
            let mut rendered = vec![String::new(); columns.len()];
            for cell in row.cells.iter().filter(|cell| !cell.text.trim().is_empty()) {
                let nearest = columns.iter().enumerate().min_by(|(_, left), (_, right)| {
                    (cell.start - **left)
                        .abs()
                        .partial_cmp(&(cell.start - **right).abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                if let Some((column, _)) = nearest {
                    if !rendered[column].is_empty() {
                        rendered[column].push(' ');
                    }
                    rendered[column].push_str(&escape_cell(cell.text.trim()));
                }
            }
            rendered
        })
        .collect();

    Some((rendered, end))
}

/// Whether non-empty cells can be rendered without changing their text order.
fn cells_are_in_reading_order(line: &LaidOutLine) -> bool {
    let mut previous_end = f64::NEG_INFINITY;
    line.cells
        .iter()
        .filter(|cell| !cell.text.trim().is_empty())
        .all(|cell| {
            let ordered = cell.start >= previous_end;
            previous_end = cell.end;
            ordered
        })
}

/// The size that carries the most characters on the page.
///
/// A drawing sheet is one body size plus a title block, so this is the body
/// size. A page of nothing but headings falls back to its smallest size, which
/// keeps every line at or above the body and none of them a heading.
fn body_font_size<'a>(lines: impl IntoIterator<Item = &'a LaidOutLine>) -> f64 {
    let mut buckets: Vec<(i64, usize)> = Vec::new();
    for line in lines {
        let chars = line.text.trim().chars().count();
        if chars == 0 {
            continue;
        }
        let key = (line.font_size * 10.0).round() as i64;
        match buckets.iter_mut().find(|(size, _)| *size == key) {
            Some((_, total)) => *total += chars,
            None => buckets.push((key, chars)),
        }
    }
    buckets
        .into_iter()
        // Ties break on the smaller size, so a page split evenly between two
        // sizes reads the smaller one as body and the larger as a heading.
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
        .map(|(size, _)| size as f64 / 10.0)
        .unwrap_or(0.0)
}

/// A line of bullet glyphs and spaces with no words: cover decoration.
///
/// A single bullet is left alone. It can be a list marker whose text the
/// layout put on the next line, and 85 of the 89 bullet-only lines measured
/// across the delivered corpora are one glyph. Only a run of two or more is
/// unambiguous decoration: `•••••` and `••   • • •` on page 1 of
/// BSI_PD_6705-3, which the cover's large font otherwise promotes to `##`.
/// A real list item carries words, so `list_item` still owns those.
fn is_bullet_decoration(text: &str) -> bool {
    let mut bullets = 0;
    for character in text.chars() {
        if BULLETS.contains(&character) {
            bullets += 1;
        } else if !character.is_whitespace() {
            return false;
        }
    }
    bullets >= 2
}

/// Whether a line carries any character a reader can see.
///
/// A control character is not text. A font with no ToUnicode map decodes to
/// U+0000 (#6), and `trim` does not remove it, so a line of nothing but NULs
/// passed the empty check, earned a heading marker, and reached the reader as
/// `## ` once `sanitize_text_layer` dropped the NULs. Four such lines sit on
/// page 1 of BSI_PD_6705-3 in `part-a-hybrid-1218`.
fn has_visible_text(text: &str) -> bool {
    text.chars().any(|c| !c.is_control() && !c.is_whitespace())
}

/// `##` for a chapter heading, `###` for a section heading, `None` for body.
fn heading_level(line: &LaidOutLine, body: f64) -> Option<usize> {
    let text = line.text.trim();
    if !has_visible_text(text) || text.chars().count() > HEADING_MAX_CHARS {
        return None;
    }
    // A heading names; it does not assert. A line that ends a sentence is
    // prose however large it is set.
    if ends_a_sentence(text) {
        return None;
    }
    // A body size of zero means every line was blank, and no line is a
    // heading against nothing.
    if body <= 0.0 {
        return None;
    }
    let ratio = line.font_size / body;
    if ratio >= CHAPTER_SIZE_RATIO {
        Some(2)
    } else if ratio >= HEADING_SIZE_RATIO {
        Some(3)
    } else {
        None
    }
}

/// The separate headings a heading line carries, one per column.
///
/// Page 28 of BSI_PD_6705-3 puts `Revisions` at x=65.8 and `Information on
/// standards` at x=326.9 on one baseline at y=323.78, both 17.35pt: the two
/// column headings of a two-column page, 197.8pt apart. Fused, they reached the
/// reader as `## Revisions Information on standards`, which names nothing.
///
/// A page number sharing the heading's baseline is not a second heading, and a
/// stretched word gap inside one heading is not a column gutter, so every cell
/// must carry words of its own and every gap must be a gutter.
fn heading_columns(line: &LaidOutLine) -> Option<Vec<&str>> {
    let cells: Vec<&Cell> = line
        .cells
        .iter()
        .filter(|cell| has_visible_text(cell.text.trim()))
        .collect();
    if cells.len() < 2 {
        return None;
    }
    let gutter = HEADING_COLUMN_GUTTER * line.font_size;
    let mut previous_end = f64::NEG_INFINITY;
    let mut headings = Vec::with_capacity(cells.len());
    for cell in cells {
        let text = cell.text.trim();
        if is_page_number(text) || cell.start - previous_end < gutter {
            return None;
        }
        previous_end = cell.end;
        headings.push(text);
    }
    Some(headings)
}

/// Whether a line ends a sentence instead of naming a section.
///
/// Measured on page 28 of BSI_PD_6705-3 (`part-a-hybrid-1218`): the back matter
/// sets its opening paragraph at 14.4pt and 20.16pt over 7.68pt body, so
/// `BSI is the independent national body responsible for preparing British
/// Standards.` and `It is incorporated by Royal Charter.` both cleared the
/// chapter ratio and reached the reader as `##`. Size alone cannot tell a
/// lead-in paragraph from a heading; a full stop can.
///
/// A detached final mark counts, because a layer that positions its
/// punctuation separately reads `Royal Charter .`. A one-word label and a
/// trailing initialism keep their heading: `Annex A.` names an annex.
fn ends_a_sentence(text: &str) -> bool {
    let text = text.trim_end();
    if !text.ends_with(|c| matches!(c, '.' | '!' | '?')) {
        return false;
    }
    let mut words = text
        .split_whitespace()
        .filter(|word| word.chars().any(char::is_alphanumeric));
    if words.next().is_none() {
        return false;
    }
    match words.next_back() {
        Some(last) => last.chars().count() >= SENTENCE_LAST_WORD_MIN_CHARS,
        None => false,
    }
}

/// Cell-start x positions, clustered by tolerance and present in at least
/// `minimum_rows` rows. Whitespace-only cells carry no column evidence.
fn columns(rows: &[LaidOutLine], tolerance: f64, minimum_rows: usize) -> Vec<f64> {
    let mut starts: Vec<f64> = rows
        .iter()
        .flat_map(|row| row.cells.iter())
        .filter(|cell| !cell.text.trim().is_empty())
        .map(|cell| cell.start)
        .collect();
    starts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let mut clusters: Vec<f64> = Vec::new();
    for start in starts {
        match clusters.last() {
            Some(last) if (start - last).abs() <= tolerance => {}
            _ => clusters.push(start),
        }
    }

    clusters.retain(|column| {
        rows.iter()
            .filter(|row| {
                row.cells.iter().any(|cell| {
                    !cell.text.trim().is_empty() && (cell.start - column).abs() <= tolerance
                })
            })
            .count()
            >= minimum_rows
    });
    clusters
}

fn push_table(out: &mut String, rows: &[Vec<String>]) {
    for (index, row) in rows.iter().enumerate() {
        out.push('|');
        for cell in row {
            out.push(' ');
            out.push_str(cell);
            out.push_str(" |");
        }
        out.push('\n');
        if index == 0 {
            out.push('|');
            for _ in row {
                out.push_str(" --- |");
            }
            out.push('\n');
        }
    }
}

/// The markdown list item for a bullet, dash, lettered or numbered marker.
/// The document's `a)` and `1)` markers stay intact after the markdown dash.
fn list_item(text: &str) -> Option<String> {
    let mut chars = text.chars();
    let first = chars.next()?;
    let marker = BULLETS.contains(&first)
        || (matches!(first, '-' | '\u{2013}' | '\u{2014}') && chars.as_str().starts_with(' '));
    if marker {
        let rest = chars.as_str().trim_start();
        return (!rest.is_empty()).then(|| format!("- {rest}"));
    }

    let marker_end = text.find(char::is_whitespace)?;
    if !bare_enumerator(&text[..marker_end]) {
        return None;
    }
    let rest = text[marker_end..].trim();
    // A run of bare markers is a table's footnote-reference column, not a list.
    // PD 6705-3:2009 Table 7 carries `A) B), C)` and `G) G)` as cells. Bulleting
    // them invented markup and broke the run the table detector reads (#10).
    if rest
        .split_whitespace()
        .all(|token| bare_enumerator(token.trim_end_matches([',', ';', '.'])))
    {
        return None;
    }
    (!rest.is_empty()).then(|| format!("- {text}"))
}

/// A bare enumerator: one letter or a run of digits, then `)`. `A)`, `12)`.
fn bare_enumerator(token: &str) -> bool {
    let Some(enumerator) = token.strip_suffix(')') else {
        return false;
    };
    !enumerator.is_empty()
        && (enumerator
            .chars()
            .all(|character| character.is_ascii_digit())
            || (enumerator.chars().count() == 1
                && enumerator
                    .chars()
                    .next()
                    .is_some_and(|character| character.is_ascii_alphabetic())))
}

/// A paragraph line, with a leading `#` escaped so it cannot open a heading.
fn escape_prose(text: &str) -> String {
    if text.starts_with('#') {
        format!("\\{text}")
    } else {
        text.to_string()
    }
}

/// A table cell, with `|` escaped so it cannot end the cell.
fn escape_cell(text: &str) -> String {
    text.replace('|', "\\|")
}

/// A blank line before a block, unless the output already ends on one.
fn push_blank(out: &mut String) {
    if out.is_empty() || out.ends_with("\n\n") {
        return;
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push('\n');
}

#[cfg(test)]
mod tests;

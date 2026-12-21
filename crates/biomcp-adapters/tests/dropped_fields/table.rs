//! Remove one named column across every row of a delimited publisher table.
use super::super::Check;

pub(super) struct Table<'a> {
    prologue: &'a str,
    rows: Vec<csv::StringRecord>,
    delimiter: u8,
}

impl<'a> Table<'a> {
    pub(super) fn read(text: &'a str, delimiter: u8, preamble_lines: usize) -> Check<Self> {
        let mut start = 0;
        for _ in 0..preamble_lines {
            start += text[start..].find('\n').ok_or("missing table header")? + 1;
        }
        let (prologue, table) = text.split_at(start);
        let rows = csv::ReaderBuilder::new()
            .has_headers(false)
            .delimiter(delimiter)
            .from_reader(table.as_bytes())
            .records()
            .collect::<Result<Vec<_>, _>>()?;
        if rows.len() < 2 {
            return Err("recorded table has no rows".into());
        }
        Ok(Self {
            prologue,
            rows,
            delimiter,
        })
    }

    pub(super) fn columns(&self) -> impl Iterator<Item = &str> {
        self.rows
            .first()
            .into_iter()
            .flat_map(csv::StringRecord::iter)
    }

    pub(super) fn remove(&self, column: usize) -> Check<String> {
        let mut output = csv::WriterBuilder::new()
            .delimiter(self.delimiter)
            .from_writer(self.prologue.as_bytes().to_vec());
        for row in &self.rows {
            output.write_record(
                row.iter()
                    .enumerate()
                    .filter_map(|(index, field)| (index != column).then_some(field)),
            )?;
        }
        Ok(String::from_utf8(output.into_inner()?)?)
    }
}

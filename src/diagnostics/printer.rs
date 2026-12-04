use std::cmp;
use crate::diagnostics::Diagnostic;
use crate::text::SourceText;

pub struct DiagnosticPrinter<'a> {
    text: &'a SourceText,
    diagnostics: &'a [Diagnostic],
}

const PREFIX_LENGTH: usize = 7;

impl<'a> DiagnosticPrinter<'a> {
    pub fn new(text: &'a SourceText, diagnostics: &'a [Diagnostic]) -> Self {
        Self {text, diagnostics}
    }

    pub fn stringify_diagnostic(&self, diagnostic: &Diagnostic) -> String {
        let line_idx = self.text.line_index(diagnostic.span.start);
        let line = self.text.get_line(line_idx);
        let line_start = self.text.line_start(line_idx);

        let column = diagnostic.span.start - line_start;
        let prefix = line.get(cmp::max(0, column as isize - PREFIX_LENGTH as isize) as usize..column).unwrap_or("");
    }
}
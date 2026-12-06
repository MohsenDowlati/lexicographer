use std::cmp;
use crate::diagnostics::Diagnostic;
use crate::text::SourceText;
use crossterm::style::Stylize;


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
        let prefix_start = cmp::max(0, column as isize - PREFIX_LENGTH as isize) as usize;
        let prefix_end = column;
        let suffix_start = cmp::min(column+diagnostic.span.length(), line.len())+1;
        let suffix_end = cmp::min(suffix_start+PREFIX_LENGTH, line.len());

        let prefix = &line[prefix_start..prefix_end];
        let span = &line[prefix_end..suffix_start];
        let suffix = &line[suffix_start..suffix_end];

        let indent = cmp::min(PREFIX_LENGTH,column);
        let arrow_pointers = format!("{:indent$}{}","",std::iter::repeat(
            '^'
        ).take(
            diagnostic.span.length()
        ).collect::<String>(), indent = indent);
        let arrow_line = format!("{:indent$}|", "", indent = indent);

        let error_message = format!("{:indent$}+-- {}", "", diagnostic.message,indent = indent);

        format!(
            "{}{}{}\n{}\n{}\n{}",
            prefix,
            span.red(),
            suffix,
            arrow_pointers,
            arrow_line,
            error_message
        )
    }

    pub fn print_diagnostics(&self) {
        for diagnostic in self.diagnostics  {
            println!("{}", self.stringify_diagnostic(&diagnostic));
        }
    }
}
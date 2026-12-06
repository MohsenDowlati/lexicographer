pub mod printer;

use std::cell::RefCell;
use std::rc::Rc;
use crate::ast::lexer::{TextSpan, Token, TokenType};

pub enum DiagnosticKind {
    Error,
    Warning,
    Info
}
pub struct Diagnostic {
    pub message: String,
    pub span: TextSpan,
    pub kind: DiagnosticKind,
}

pub type DiagnosticCollectorCell = Rc<RefCell<DiagnosticCollector>>;

impl Diagnostic {
    pub fn new(message: String, span: TextSpan, kind: DiagnosticKind) -> Self {
        Self{message, span, kind}
    }


}

pub struct DiagnosticCollector {
    pub diagnostics: Vec<Diagnostic>,
}

impl DiagnosticCollector {
    pub fn new() -> Self {
        Self{diagnostics: Vec::new()}
    }

    fn report_error(&mut self, message: String, span: TextSpan) {
        let error = Diagnostic::new(message, span, DiagnosticKind::Error);
        self.diagnostics.push(error);
    }

    fn report_warning(&mut self, message: String, span: TextSpan) {
        let warning = Diagnostic::new(message, span, DiagnosticKind::Warning);
        self.diagnostics.push(warning);
    }

    fn report_info(&mut self, message: String, span: TextSpan) {
        let info = Diagnostic::new(message, span, DiagnosticKind::Info);
        self.diagnostics.push(info);
    }

    pub fn error_unexpected_token(&mut self,expected: &TokenType,token:&Token) {
        self.report_error(format!("Expected <{}>, found <{}>",expected,token.token_type),token.text.clone())
    }

    pub fn error_expected_expr(&mut self,token:&Token) {
        self.report_error(format!("Expected expression, found <{}>",token.token_type),token.text.clone())
    }


}
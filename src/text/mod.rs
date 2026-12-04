pub struct SourceText {
    text: String,

}

impl SourceText {
    pub fn new(text: String) -> Self {
        Self { text }
    }

    pub fn line_index(&self, pos:usize) -> usize {
        self.text[..pos].lines().count()
    }

    pub fn get_line(&self, idx:usize) -> &str {
        self.text.lines().nth(idx).unwrap()
    }
}
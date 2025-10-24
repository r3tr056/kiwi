use crate::span::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum Frag {
    Text(String),
    Var {
        src: String,
        span: Span,
        trim_left: bool,
        trim_right: bool,
    },
    Block {
        src: String,
        span: Span,
        trim_left: bool,
        trim_right: bool,
    },
}

#[derive(Debug, Clone)]
pub struct TemplLexerOptions {
    pub trim_blocks: bool,
    pub lstrip_blocks: bool,
    pub keep_trailing_newline: bool,
    pub line_statement_prefix: Option<String>,
    pub line_comment_prefix: Option<String>,
}

impl Default for TemplLexerOptions {
    fn default() -> Self {
        Self {
            trim_blocks: false,
            lstrip_blocks: false,
            keep_trailing_newline: false,
            line_statement_prefix: None,
            line_comment_prefix: None,
        }
    }
}

pub struct TemplLexer<'a> {
    src: &'a str,
    pos: usize,
    line: u32,
    col: u32,
    opts: TemplLexerOptions,
}

impl<'a> TemplLexer<'a> {
    pub fn new(src: &'a str, opts: TemplLexerOptions) -> Self {
        Self {
            src,
            pos: 0,
            line: 1,
            col: 1,
            opts,
        }
    }

    pub fn starts_with(&self, s: &str) -> bool {
        self.src[self.pos..].starts_with(s)
    }

    fn bump_n(&mut self, n: usize) {
        for _ in 0..n {
            if let Some(c) = self.src[self.pos..].chars().next() {
                self.pos += c.len_utf8();
                if c == '\n' {
                    self.line += 1;
                    self.col = 1;
                } else {
                    self.col += 1;
                }
            } else {
                break;
            }
        }
    }

    fn take_until(&mut self, pat: &str) -> Option<(String, Span)> {
        let start_pos = self.pos;
        let start_span = Span::new(self.pos, self.pos, self.line, self.col);
        if let Some(idx) = self.src[self.pos..].find(pat) {
            let content = &self.src[self.pos..self.pos + idx];
            self.pos += idx;
            let span = Span::new(start_pos, self.pos, start_span.line, start_span.col);
            Some((content.to_string(), span))
        } else {
            None
        }
    }

    fn flush_text(out: &mut Vec<Frag>, buf: &mut String) {
        if !buf.is_empty() {
            out.push(Frag::Text(std::mem::take(buf)));
        }
    }

    pub fn tokenize(mut self) -> Vec<Frag> {
        let mut out = Vec::new();
        let mut text_buf = String::new();

        // Optional: preprocess line statements
        let lines: Vec<&str> = self.src.split_inclusive('\n').collect();
        if self.opts.line_statement_prefix.is_some() || self.opts.line_comment_prefix.is_some() {
            let lsp = self.opts.line_statement_prefix.as_deref();
            let lcp = self.opts.line_comment_prefix.as_deref();
            let mut pre = String::new();
            for line in lines {
                let trimmed = line.trim_start();
                if let Some(prefix) = lcp {
                    if trimmed.starts_with(prefix) {
                        // drop line comment entirely
                        continue;
                    }
                }
                if let Some(prefix) = lsp {
                    if trimmed.starts_with(prefix) {
                        // Convert to a block tag line: replace prefix with '{%' and append '%}'
                        let idx = line.find(prefix).unwrap();
                        let before = &line[..idx];
                        let after = &trimmed[prefix.len()..];
                        pre.push_str(before);
                        pre.push_str("{% ");
                        pre.push_str(after.trim_end_matches('\n').trim());
                        pre.push_str(" %}");
                        if line.ends_with('\n') {
                            pre.push('\n');
                        }
                        continue;
                    }
                }
                pre.push_str(line);
            }
            self.src = Box::leak(pre.into_boxed_str());
            self.pos = 0;
            self.line = 1;
            self.col = 1;
        }

        while self.pos < self.src.len() {
            // find next tag start
            let rest = &self.src[self.pos..];
            let next_var = rest.find("{{");
            let next_blk = rest.find("{%");
            let next_cmt = rest.find("{#");

            let mut next = None;
            for cand in [
                next_var.map(|i| (i, "{{")),
                next_blk.map(|i| (i, "{%")),
                next_cmt.map(|i| (i, "{#")),
            ]
            .into_iter()
            .flatten()
            {
                next = Some(match next {
                    None => cand,
                    Some((best_i, best_s)) => {
                        if cand.0 < best_i {
                            cand
                        } else {
                            (best_i, best_s)
                        }
                    }
                });
            }

            if let Some((i, tag)) = next {
                // emit text up to tag
                text_buf.push_str(&rest[..i]);
                self.bump_n(i);

                // Handle tag
                match tag {
                    "{{" => {
                        // Flush text before variable
                        Self::flush_text(&mut out, &mut text_buf);
                        
                        let trim_left = self.src[self.pos + 2..].starts_with('-');
                        self.bump_n(2 + if trim_left { 1 } else { 0 });
                        if let Some((content, span)) = self.take_until("}}") {
                            let trim_right = content.ends_with('-');
                            let content = content.trim_end_matches('-').trim().to_string();
                            self.bump_n(2);
                            out.push(Frag::Var {
                                src: content,
                                span,
                                trim_left,
                                trim_right,
                            });
                            // Handle whitespace trimming on the right
                            if trim_right {
                                let after = &self.src[self.pos..];
                                let mut cut = 0usize;
                                for c in after.chars() {
                                    if c == ' ' || c == '\t' || c == '\r' {
                                        cut += c.len_utf8();
                                        continue;
                                    }
                                    if c == '\n' {
                                        cut += c.len_utf8();
                                        break;
                                    }
                                    break;
                                }
                                if cut > 0 {
                                    self.bump_n(cut);
                                }
                            }
                        }
                    }
                    "{%" => {
                        // Flush text before block tag
                        Self::flush_text(&mut out, &mut text_buf);
                        
                        let trim_left = self.src[self.pos + 2..].starts_with('-');
                        self.bump_n(2 + if trim_left { 1 } else { 0 });
                        if let Some((content_raw, span)) = self.take_until("%}") {
                            let trim_right = content_raw.ends_with('-');
                            let content_core = content_raw.trim_end_matches('-').to_string();
                            self.bump_n(2);

                            out.push(Frag::Block {
                                src: content_core.trim().to_string(),
                                span,
                                trim_left,
                                trim_right,
                            });

                            if self.opts.trim_blocks || trim_right {
                                // remove the first newline following a block tag
                                if self.pos < self.src.len()
                                    && self.src[self.pos..].starts_with('\n')
                                {
                                    self.bump_n(1);
                                }
                            }
                        }
                    }
                    "{#" => {
                        // Flush text before comment
                        Self::flush_text(&mut out, &mut text_buf);
                        
                        // comment: supports minus trim too
                        let trim_left = self.src[self.pos + 2..].starts_with('-');
                        self.bump_n(2 + if trim_left { 1 } else { 0 });
                        if let Some((_content, _span)) = self.take_until("#}") {
                            let trim_right = self.src[self.pos - 2..self.pos].ends_with('-');
                            self.bump_n(2);
                            
                            if trim_right {
                                // strip following spaces/tabs and first newline
                                let after = &self.src[self.pos..];
                                if let Some(mut cut) =
                                    after.find(|c: char| !(c == ' ' || c == '\t' || c == '\r'))
                                {
                                    if after.as_bytes().get(cut) == Some(&b'\n') {
                                        cut += 1;
                                    }
                                    self.bump_n(cut);
                                }
                            }
                        }
                    }
                    _ => unreachable!(),
                }
            } else {
                // no more tags: emit remaining text
                text_buf.push_str(rest);
                self.pos = self.src.len();
                break;
            }
        }

        // trailing newline handling
        if !self.opts.keep_trailing_newline {
            if text_buf.ends_with('\n') {
                text_buf.pop();
            }
        }

        Self::flush_text(&mut out, &mut text_buf);
        out
    }
}

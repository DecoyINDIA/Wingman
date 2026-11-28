use crate::{ErrorCode, ProviderError};

pub(crate) struct SseFrame {
    pub data: String,
    pub event: Option<String>,
}

/// Byte-oriented SSE framing keeps UTF-8 sequences intact across network chunks.
/// Supports LF, CRLF, CR, comments, multiple data lines, and a leading UTF-8 BOM.
pub(crate) struct SseDecoder {
    line: Vec<u8>,
    data: Vec<u8>,
    event: Option<String>,
    pending_cr: bool,
    first_line: bool,
    limit: usize,
}

impl SseDecoder {
    pub fn new(limit: usize) -> Self {
        Self {
            line: Vec::new(),
            data: Vec::new(),
            event: None,
            pending_cr: false,
            first_line: true,
            limit,
        }
    }

    pub fn push(&mut self, bytes: &[u8]) -> Result<Vec<SseFrame>, ProviderError> {
        let mut frames = Vec::new();
        for &byte in bytes {
            if self.pending_cr {
                self.pending_cr = false;
                if byte == b'\n' {
                    continue;
                }
            }
            if byte == b'\r' || byte == b'\n' {
                if let Some(frame) = self.finish_line()? {
                    frames.push(frame);
                }
                self.pending_cr = byte == b'\r';
            } else {
                if self.line.len() + self.data.len() + self.event.as_ref().map_or(0, String::len)
                    >= self.limit
                {
                    return Err(ProviderError::new(ErrorCode::ResponseTooLarge));
                }
                self.line.push(byte);
            }
        }
        Ok(frames)
    }

    fn finish_line(&mut self) -> Result<Option<SseFrame>, ProviderError> {
        let bytes = std::mem::take(&mut self.line);
        let mut line = std::str::from_utf8(&bytes)
            .map_err(|_| ProviderError::new(ErrorCode::MalformedResponse))?;
        if self.first_line {
            line = line.strip_prefix('\u{feff}').unwrap_or(line);
            self.first_line = false;
        }
        if line.is_empty() {
            if self.data.is_empty() {
                self.event = None;
                return Ok(None);
            }
            self.data.pop(); // each data field appends exactly one newline
            let data = String::from_utf8(std::mem::take(&mut self.data))
                .map_err(|_| ProviderError::new(ErrorCode::MalformedResponse))?;
            return Ok(Some(SseFrame {
                data,
                event: self.event.take(),
            }));
        }
        if line.starts_with(':') {
            return Ok(None);
        }
        let (name, value) = line.split_once(':').unwrap_or((line, ""));
        let value = value.strip_prefix(' ').unwrap_or(value);
        match name {
            "data" => {
                if self.data.len() + value.len() + 1 > self.limit {
                    return Err(ProviderError::new(ErrorCode::ResponseTooLarge));
                }
                self.data.extend_from_slice(value.as_bytes());
                self.data.push(b'\n');
            }
            "event" => self.event = Some(value.to_owned()),
            _ => {} // id/retry are not authority to replay a generation
        }
        Ok(None)
    }

    pub fn has_partial_frame(&self) -> bool {
        !self.line.is_empty() || !self.data.is_empty() || self.event.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fragmented_unicode_crlf_and_multiline_preserve_content() {
        let input = "\u{feff}: keepalive\r\ndata: ନମସ୍କାର 🪽\r\ndata: second\r\n\r\n";
        let mut decoder = SseDecoder::new(1024);
        let frames: Vec<_> = input
            .as_bytes()
            .iter()
            .flat_map(|byte| decoder.push(&[*byte]).unwrap())
            .collect();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].data, "ନମସ୍କାର 🪽\nsecond");
        assert!(!decoder.has_partial_frame());
    }

    #[test]
    fn supports_cr_only_and_multiple_events() {
        let mut decoder = SseDecoder::new(128);
        let frames = decoder
            .push(b"event: error\rdata: {}\r\rdata: [DONE]\n\n")
            .unwrap();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].event.as_deref(), Some("error"));
        assert!(frames[1].event.is_none());
    }

    #[test]
    fn bounds_unterminated_and_multiline_frames() {
        let mut decoder = SseDecoder::new(16);
        assert_eq!(
            decoder.push(&[b'x'; 17]).err().unwrap().code,
            ErrorCode::ResponseTooLarge
        );
        let mut decoder = SseDecoder::new(20);
        assert!(decoder.push(b"data: 123456789\ndata: 123456789\n").is_err());
    }

    #[test]
    fn refuses_invalid_utf8_and_identifies_truncation() {
        assert_eq!(
            SseDecoder::new(30)
                .push(b"data: \xff\n\n")
                .err()
                .unwrap()
                .code,
            ErrorCode::MalformedResponse
        );
        let mut decoder = SseDecoder::new(30);
        decoder.push(b"data: {\"partial\"").unwrap();
        assert!(decoder.has_partial_frame());
    }
}

use super::*;
use std::io::Write;
pub struct Console<W: Write + Send> {
    writer: Mutex<W>,
}
impl<W: Write + Send> Console<W> {
    pub fn new(writer: W) -> Self {
        Self {
            writer: Mutex::new(writer),
        }
    }
}
fn append(line: &mut String, group: &str, fields: &Fields) {
    use std::fmt::Write;
    for (k, v) in fields {
        let key = format!("{group}.{k}");
        match v {
            Value::Text(v) => {
                write!(line, " {key:?}={v:?}").unwrap();
            }
            Value::Int(v) => {
                write!(line, " {key:?}={v}").unwrap();
            }
            Value::Bool(v) => {
                write!(line, " {key:?}={v}").unwrap();
            }
        }
    }
}
impl<W: Write + Send> Sink for Console<W> {
    fn enabled(&self, _: Level) -> bool {
        true
    }
    fn write(&self, r: Record) -> Result<(), SinkError> {
        let mut line = format!(
            "timestamp_ms={} level={} service={:?} message={:?}",
            r.timestamp_ms,
            r.level.as_str(),
            r.service,
            r.message
        );
        append(&mut line, "fields", &r.fields);
        append(&mut line, "scope", &r.scope);
        append(&mut line, "error", &r.error);
        append(&mut line, "error_fields", &r.error_fields);
        line.push('\n');
        self.writer
            .lock()
            .expect("writer panicked")
            .write_all(line.as_bytes())
            .map_err(|e| Box::new(e) as SinkError)
    }
    fn flush(&self) -> Result<(), SinkError> {
        self.writer
            .lock()
            .expect("writer panicked")
            .flush()
            .map_err(|e| Box::new(e) as SinkError)
    }
}
pub struct Discard;
impl Sink for Discard {
    fn enabled(&self, _: Level) -> bool {
        false
    }
    fn write(&self, _: Record) -> Result<(), SinkError> {
        Ok(())
    }
    fn flush(&self) -> Result<(), SinkError> {
        Ok(())
    }
}
#[derive(Default)]
pub struct Memory {
    records: Mutex<Vec<Record>>,
}
impl Memory {
    pub fn records(&self) -> Vec<Record> {
        self.records.lock().expect("memory sink panicked").clone()
    }
}
impl Sink for Memory {
    fn enabled(&self, _: Level) -> bool {
        true
    }
    fn write(&self, r: Record) -> Result<(), SinkError> {
        self.records.lock().expect("memory sink panicked").push(r);
        Ok(())
    }
    fn flush(&self) -> Result<(), SinkError> {
        Ok(())
    }
}

//! Just enough of the WebAssembly binary format to list a module's exports.

/// The names of the exports of a module.
pub fn export_names(module: &[u8]) -> Result<Vec<String>, String> {
    let mut reader = Reader { bytes: module };
    if reader.take(4)? != b"\0asm" {
        return Err("not a WebAssembly module".into());
    }
    if reader.take(4)? != [1, 0, 0, 0] {
        return Err("not a version 1 WebAssembly module".into());
    }
    while !reader.bytes.is_empty() {
        let id = reader.byte()?;
        let size = reader.u32()? as usize;
        let mut section = Reader {
            bytes: reader.take(size)?,
        };
        // The export section.
        if id == 7 {
            let count = section.u32()?;
            let mut names = Vec::new();
            for _ in 0..count {
                let length = section.u32()? as usize;
                let name = std::str::from_utf8(section.take(length)?)
                    .map_err(|_| "an export name is not UTF-8")?;
                names.push(name.to_string());
                // The kind and the index.
                section.byte()?;
                section.u32()?;
            }
            return Ok(names);
        }
    }
    Ok(Vec::new())
}

struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        if count > self.bytes.len() {
            return Err("the module is truncated".into());
        }
        let (taken, rest) = self.bytes.split_at(count);
        self.bytes = rest;
        Ok(taken)
    }

    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    /// An unsigned LEB128 number of at most 32 bits.
    fn u32(&mut self) -> Result<u32, String> {
        let mut value = 0u32;
        for shift in (0..35).step_by(7) {
            let byte = self.byte()?;
            let bits = u32::from(byte & 0x7f);
            if shift == 28 && bits > 0x0f {
                return Err("a number in the module is too large".into());
            }
            value |= bits << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err("a number in the module is too large".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &[u8] = b"\0asm\x01\0\0\0";

    fn module(sections: &[(u8, Vec<u8>)]) -> Vec<u8> {
        let mut bytes = HEADER.to_vec();
        for (id, body) in sections {
            bytes.push(*id);
            bytes.push(body.len() as u8);
            bytes.extend(body);
        }
        bytes
    }

    fn export(name: &str, kind: u8, index: u8) -> Vec<u8> {
        let mut bytes = vec![name.len() as u8];
        bytes.extend(name.as_bytes());
        bytes.extend([kind, index]);
        bytes
    }

    #[test]
    fn lists_the_exports() {
        let mut exports = vec![2];
        exports.extend(export("memory", 2, 0));
        exports.extend(export("fivers_abi_version", 0, 3));
        // A type section first, which is skipped.
        let bytes = module(&[(1, vec![1, 0x60, 0, 0]), (7, exports)]);
        assert_eq!(
            export_names(&bytes).unwrap(),
            ["memory", "fivers_abi_version"]
        );
    }

    #[test]
    fn a_module_without_exports() {
        assert!(export_names(HEADER).unwrap().is_empty());
        assert!(export_names(&module(&[(1, vec![0])])).unwrap().is_empty());
    }

    #[test]
    fn bad_modules() {
        assert_eq!(
            export_names(b"\0asm").unwrap_err(),
            "the module is truncated"
        );
        assert_eq!(
            export_names(b"\x7fELF\x01\0\0\0").unwrap_err(),
            "not a WebAssembly module"
        );
        assert_eq!(
            export_names(b"\0asm\x0d\0\x01\0").unwrap_err(),
            "not a version 1 WebAssembly module"
        );
        // A section longer than the module.
        let mut bytes = HEADER.to_vec();
        bytes.extend([7, 10, 1]);
        assert_eq!(export_names(&bytes).unwrap_err(), "the module is truncated");
        // An export count of more than 32 bits.
        let mut bytes = HEADER.to_vec();
        bytes.extend([7, 5, 0xff, 0xff, 0xff, 0xff, 0x7f]);
        assert_eq!(
            export_names(&bytes).unwrap_err(),
            "a number in the module is too large"
        );
    }

    #[test]
    fn long_numbers() {
        let mut reader = Reader {
            bytes: &[0xe5, 0x8e, 0x26, 0xff, 0xff, 0xff, 0xff, 0x0f],
        };
        assert_eq!(reader.u32().unwrap(), 624_485);
        assert_eq!(reader.u32().unwrap(), u32::MAX);
    }
}

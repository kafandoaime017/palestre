use std::{fs, io, io::Read, path::PathBuf};

use palestre::pbc::{Fault, LoadError, Program};

fn pbc(constants: &[i64], code: &[u8]) -> Vec<u8> {
    let mut bytes = b"PBC1\x01\x00".to_vec();
    bytes.extend_from_slice(&u16::try_from(constants.len()).unwrap().to_be_bytes());
    for value in constants {
        bytes.extend_from_slice(&value.to_be_bytes());
    }
    bytes.extend_from_slice(&u32::try_from(code.len()).unwrap().to_be_bytes());
    bytes.extend_from_slice(code);
    bytes
}

#[test]
fn loads_minimal_file_and_big_endian_signed_constants() {
    let minimal = b"PBC1\x01\x00\x00\x00\x00\x00\x00\x01\x00";
    let program = Program::from_bytes(minimal).unwrap();
    assert!(program.constants().is_empty());
    assert_eq!(program.code(), &[0]);

    // Deux constantes : 256 et -2. Code HALT. Encodage écrit indépendamment.
    let bytes = [
        0x50, 0x42, 0x43, 0x31, 1, 0, 0, 2, 0, 0, 0, 0, 0, 0, 1, 0, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xfe, 0, 0, 0, 1, 0,
    ];
    let program = Program::from_bytes(&bytes).unwrap();
    assert_eq!(program.constants(), &[256, -2]);
    assert_eq!(program.code(), &[0]);
}

#[test]
fn preserves_i64_extremes_and_code_bytes() {
    let constants = [i64::MIN, -1, 0, i64::MAX];
    let code = [0x02, 0, 0x43, 0];
    let program = Program::from_bytes(&pbc(&constants, &code)).unwrap();
    assert_eq!(program.constants(), &constants);
    assert_eq!(program.code(), &code);
}

#[test]
fn rejects_every_truncated_prefix_and_trailing_bytes() {
    let bytes = pbc(&[42, -7], &[0x02, 0, 5, 0]);
    for end in 0..bytes.len() {
        assert_eq!(Program::from_bytes(&bytes[..end]), Err(Fault::BadHeader));
    }
    let mut extra = bytes;
    extra.push(0);
    assert_eq!(Program::from_bytes(&extra), Err(Fault::BadHeader));
}

#[test]
fn rejects_wrong_magic_version_flags_and_constant_counts() {
    let original = pbc(&[], &[0]);
    for offset in 0..6 {
        let mut bytes = original.clone();
        bytes[offset] ^= 0xff;
        assert_eq!(Program::from_bytes(&bytes), Err(Fault::BadHeader));
    }
    for count in [4096_u16, u16::MAX] {
        let mut bytes = original.clone();
        bytes[6..8].copy_from_slice(&count.to_be_bytes());
        assert_eq!(Program::from_bytes(&bytes), Err(Fault::BadHeader));
    }
}

#[test]
fn rejects_empty_excessive_or_incorrect_code_lengths() {
    assert_eq!(Program::from_bytes(&pbc(&[], &[])), Err(Fault::BadHeader));
    let original = pbc(&[], &[0]);
    for code_len in [0_u32, 2, 65536, u32::MAX] {
        let mut bytes = original.clone();
        bytes[8..12].copy_from_slice(&code_len.to_be_bytes());
        assert_eq!(Program::from_bytes(&bytes), Err(Fault::BadHeader));
    }
    assert_eq!(
        Program::from_bytes(&pbc(&[], &vec![0; 65536])),
        Err(Fault::BadHeader)
    );
}

#[test]
fn accepts_maximum_sizes_but_rejects_one_more_byte() {
    let constants = vec![-1; 4095];
    let code = vec![0; 65535];
    let mut bytes = pbc(&constants, &code);
    assert_eq!(bytes.len(), 98307);
    let program = Program::from_bytes(&bytes).unwrap();
    assert_eq!(program.constants(), constants);
    assert_eq!(program.code(), code);
    bytes.push(0);
    assert_eq!(Program::from_bytes(&bytes), Err(Fault::BadHeader));
}

#[test]
fn does_not_validate_instructions_or_jump_targets_during_loading() {
    for code in [
        vec![0xff],             // Opcode inconnu : erreur seulement si exécuté.
        vec![0x02],             // PUSHI16 tronqué, mais fichier complet.
        vec![0x01, 0, 10, 0],   // CONST 10 sans table de constantes.
        vec![0x40, 0x7f, 0xff], // Saut qui viserait hors du code.
        vec![0x02, 0, 0x43, 0], // JUMPDEST possible au milieu d'un argument.
    ] {
        let program = Program::from_bytes(&pbc(&[], &code)).unwrap();
        assert_eq!(program.code(), code);
    }
}

struct OneByteReader<'a>(&'a [u8]);

impl Read for OneByteReader<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = buffer.len().min(1);
        self.0.read(&mut buffer[..count])
    }
}

#[test]
fn accepts_partial_reads_and_reports_early_eof_as_bad_header() {
    let bytes = pbc(&[42], &[0]);
    let expected = Program::from_bytes(&bytes).unwrap();
    assert_eq!(
        Program::from_reader(OneByteReader(&bytes)).unwrap(),
        expected
    );
    assert!(matches!(
        Program::from_reader(OneByteReader(&bytes[..bytes.len() - 1])),
        Err(LoadError::BadHeader)
    ));
}

struct FailingReader;

impl Read for FailingReader {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::from(io::ErrorKind::PermissionDenied))
    }
}

#[test]
fn preserves_io_errors_instead_of_reporting_bad_header() {
    match Program::from_reader(FailingReader) {
        Err(LoadError::Io(error)) => assert_eq!(error.kind(), io::ErrorKind::PermissionDenied),
        other => panic!("Résultat inattendu : {other:?}"),
    }
}

#[derive(Default)]
struct EndlessReader {
    bytes_read: usize,
}

impl Read for EndlessReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        buffer.fill(0);
        self.bytes_read += buffer.len();
        Ok(buffer.len())
    }
}

#[test]
fn stops_reading_an_endless_stream_at_maximum_plus_one() {
    let mut reader = EndlessReader::default();
    assert!(matches!(
        Program::from_reader(&mut reader),
        Err(LoadError::BadHeader)
    ));
    assert_eq!(reader.bytes_read, 98308);
}

#[test]
fn public_corpus_loads_or_rejects_as_its_cases_require() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus");
    let mut accepted = 0;
    let mut rejected = 0;
    for category in ["nominal", "edge"] {
        for entry in fs::read_dir(root.join(category)).unwrap() {
            let path = entry.unwrap().path();
            if !path.is_dir() {
                continue;
            }
            let case = fs::read_to_string(path.join("case.toml")).unwrap();
            let result = Program::from_file(path.join("program.pbc"));
            // Seul le marqueur de refus de chargement est utilisé, pas les résultats VM.
            if case
                .lines()
                .any(|line| line.trim_start().starts_with("load_error ="))
            {
                assert!(matches!(result, Err(LoadError::BadHeader)), "{path:?}");
                rejected += 1;
            } else {
                assert!(result.is_ok(), "{path:?} : {result:?}");
                accepted += 1;
            }
        }
    }
    assert!(accepted > 0);
    assert!(rejected > 0);
}

#[test]
fn file_open_error_remains_an_io_error() {
    // Un fichier ne peut pas contenir un sous-chemin : échec indépendant des droits.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("Cargo.toml")
        .join("program.pbc");
    assert!(matches!(Program::from_file(path), Err(LoadError::Io(_))));
}

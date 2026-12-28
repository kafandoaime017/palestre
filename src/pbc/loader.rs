//! Validation du format A.1 ; aucune validation anticipée des instructions.

use std::{fmt, fs::File, io, io::Read, path::Path};

use super::{Fault, Program};

const MAX_CONSTANTS: usize = 4095;
const MAX_CODE_LEN: usize = 65535;
const MAX_FILE_SIZE: usize = 12 + 8 * MAX_CONSTANTS + MAX_CODE_LEN;
const MIN_FILE_SIZE: usize = 13;

/// Erreur lors du chargement d'un flux ou d'un fichier.
///
/// Les erreurs du système restent distinctes de la faute normative BadHeader.
/// Ce type n'ajoute aucune variante à la liste des seize Fault de B.5.
#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    BadHeader,
}

impl fmt::Display for LoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "Erreur de lecture PBC : {error}"),
            Self::BadHeader => fmt::Display::fmt(&Fault::BadHeader, formatter),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::BadHeader => None,
        }
    }
}

impl Program {
    /// Vérifie le format PBC et copie ses constantes et son code.
    ///
    /// Toute violation de A.1 renvoie BadHeader. Les instructions ne sont pas
    /// décodées : leur validité dépend de la position atteinte à l'exécution.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Fault> {
        if !(MIN_FILE_SIZE..=MAX_FILE_SIZE).contains(&bytes.len())
            || bytes.get(..4) != Some(b"PBC1".as_slice())
            || bytes.get(4) != Some(&1)
            || bytes.get(5) != Some(&0)
        {
            return Err(Fault::BadHeader);
        }

        let const_count = usize::from(u16::from_be_bytes(read_array(bytes, 6)?));
        if const_count > MAX_CONSTANTS {
            return Err(Fault::BadHeader);
        }

        // const_count est borné : ces calculs restent petits même sur 32 bits.
        let constants_end = 8 + 8 * const_count;
        let code_len = u32::from_be_bytes(read_array(bytes, constants_end)?);
        if !(1..=MAX_CODE_LEN as u32).contains(&code_len) {
            return Err(Fault::BadHeader);
        }
        let code_len = usize::try_from(code_len).map_err(|_| Fault::BadHeader)?;
        let code_start = constants_end + 4;
        if bytes.len() != code_start + code_len {
            return Err(Fault::BadHeader);
        }

        // Aucune allocation des collections du programme avant validation complète.
        let mut constants = Vec::with_capacity(const_count);
        for index in 0..const_count {
            constants.push(i64::from_be_bytes(read_array(bytes, 8 + 8 * index)?));
        }
        let code = bytes.get(code_start..).ok_or(Fault::BadHeader)?.to_vec();

        Ok(Self { constants, code })
    }

    /// Lit un flux jusqu'à EOF, avec une limite de 98308 octets, puis le valide.
    ///
    /// L'octet supplémentaire permet de rejeter un flux dépassant le maximum
    /// sans le lire en entier. Un EOF avant la fin du format est BadHeader ; une
    /// véritable erreur de lecture est conservée dans LoadError::Io.
    pub fn from_reader(reader: impl Read) -> Result<Self, LoadError> {
        let mut bytes = Vec::new();
        reader
            .take((MAX_FILE_SIZE + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(LoadError::Io)?;
        Self::from_bytes(&bytes).map_err(|_| LoadError::BadHeader)
    }

    /// Ouvre un fichier et utilise la même lecture bornée que from_reader.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, LoadError> {
        let file = File::open(path).map_err(LoadError::Io)?;
        Self::from_reader(file)
    }
}

/// Lecture locale sûre d'un entier : vérifier la plage avant de la convertir.
fn read_array<const N: usize>(bytes: &[u8], offset: usize) -> Result<[u8; N], Fault> {
    let end = offset.checked_add(N).ok_or(Fault::BadHeader)?;
    bytes
        .get(offset..end)
        .ok_or(Fault::BadHeader)?
        .try_into()
        .map_err(|_| Fault::BadHeader)
}

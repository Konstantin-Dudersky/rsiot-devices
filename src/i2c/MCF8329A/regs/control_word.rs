use bitvec::{field::BitField, order::Lsb0, view::BitView};

use super::Error;

/// Control word for I2C communication
pub struct ControlWord {
    /// 1 = read, 0 = write
    pub is_read_operation: bool,

    /// CRC enable
    pub crc_en: bool,

    /// 2, 4 or 8 bytes
    pub length: usize,

    /// Offset address
    pub address: u16,
}

impl ControlWord {
    /// Encode data to raw LSB bytes
    pub fn to_le_bytes(self) -> Result<Vec<u8>, Error> {
        let mut result = vec![0u8; 3];
        let bits = result.view_bits_mut::<Lsb0>();

        bits.set(23, self.is_read_operation);

        bits.set(22, self.crc_en);

        let length = match self.length {
            2 => 0,
            4 => 1,
            8 => 2,
            _ => return Err(Error::InvalidLengthInConrolWord(self.length)),
        };
        bits[20..22].store_le(length);

        bits[0..12].store_le(self.address);

        result.swap(0, 2);

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_encode() -> anyhow::Result<()> {
        let word = ControlWord {
            is_read_operation: false,
            crc_en: true,
            length: 32,
            address: 0x80,
        };
        let result = word.to_le_bytes()?;
        println!("{:X?}", result);
        assert_eq!(result, [0x50, 0x00, 0x80]);

        let word = ControlWord {
            is_read_operation: false,
            crc_en: true,
            length: 64,
            address: 0x80,
        };
        let result = word.to_le_bytes()?;
        println!("{:X?}", result);
        assert_eq!(result, [0x60, 0x00, 0x80]);

        let word = ControlWord {
            is_read_operation: true,
            crc_en: true,
            length: 32,
            address: 0x80,
        };
        let result = word.to_le_bytes()?;
        println!("{:X?}", result);
        assert_eq!(result, [0xD0, 0x00, 0x80]);

        Ok(())
    }
}

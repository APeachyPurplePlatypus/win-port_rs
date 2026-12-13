//! What a power can buy in Europe besides goods and people, and at what price.

use crate::record::{field_position, table_byte_mut, Record};

pub const PURCHASE_RECORD_BYTES: usize = 6;
pub const PURCHASE_COUNT: usize = 6;

const FIRST_BYTE_OFFSET: usize = 0;
pub const UNIT_KIND_OFFSET: usize = 1;
const TAX_CUT_OFFSET: usize = 2;
const FOURTH_BYTE_OFFSET: usize = 3;
pub const PRICE_OFFSET: usize = 4;

/// A kind of unit, its price and what buying it does to the tax rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Purchase(pub [u8; PURCHASE_RECORD_BYTES]);

impl Record for Purchase {
    const BYTE_COUNT: usize = PURCHASE_RECORD_BYTES;

    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl AsMut<[u8]> for Purchase {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Purchase {
    pub const BLANK: Purchase = Purchase([0; PURCHASE_RECORD_BYTES]);
}

pub type PurchaseTable = [Purchase; PURCHASE_COUNT];

/// What `setup_purchase` writes into one entry. Of every number but the price only the low
/// byte is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PurchaseSetup {
    pub first_byte: i16,
    pub unit_kind: i16,
    pub price: i16,
    pub tax_cut: i16,
    pub fourth_byte: i16,
}

/// The original's `setup_purchase`: fills in one entry of the table. The original does not
/// check the entry's number.
pub fn setup_purchase(purchases: &mut PurchaseTable, setup: PurchaseSetup, entry: i16) {
    const ROUTINE: &str = "setup_purchase";

    let bytes = [
        (FIRST_BYTE_OFFSET, setup.first_byte as u8),
        (UNIT_KIND_OFFSET, setup.unit_kind as u8),
        (TAX_CUT_OFFSET, setup.tax_cut as u8),
        (PRICE_OFFSET, setup.price.to_le_bytes()[0]),
        (PRICE_OFFSET + 1, setup.price.to_le_bytes()[1]),
        (FOURTH_BYTE_OFFSET, setup.fourth_byte as u8),
    ];
    for (offset, byte) in bytes {
        let position = field_position::<Purchase>(entry, offset);
        *table_byte_mut(purchases, position, ROUTINE) = byte;
    }
}

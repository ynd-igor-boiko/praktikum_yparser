use crate::errors::ParserErrors;
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::str::FromStr;

pub(crate) const MAGIC: u32 = 0x5950424E; // 🔥

/// Represents a type of financial operation.
///
/// This enum is used to describe what kind of transaction occurred:
/// a transfer between users, a withdrawal, or a deposit.
#[derive(Debug, PartialEq, Clone)]
pub enum Operation {
    Transfer,
    Withdrawal,
    Deposit,
}

/// Represents the processing status of a transaction.
///
/// This enum is used to indicate whether a transaction succeeded,
/// failed, or is still pending.
#[derive(Debug, PartialEq, Clone)]
pub enum Status {
    Success,
    Failure,
    Pending,
}

/// Trait for encoding and decoding enums into compact binary form.
///
/// Enums implementing this trait can be:
/// - converted to a static string (`as_str`)
/// - serialized into a `u8` (`to_u8`)
/// - deserialized from `u8` (`from_u8`)
/// - deserialized from `str` (`from_str`)
pub(crate) trait EnumEncoder: Sized {
    // Returns a static uppercase string representation of the enum.
    fn as_str(&self) -> &'static str;
    /// Attempts to construct an enum value from an 8-bit unsigned integer.
    fn from_u8(v: u8) -> Result<Self, ParserErrors>;
    /// Encodes the enum into a compact 8-bit unsigned integer.
    fn to_u8(&self) -> u8;
}

impl EnumEncoder for Operation {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Transfer => "TRANSFER",
            Self::Deposit => "DEPOSIT",
            Self::Withdrawal => "WITHDRAWAL",
        }
    }

    fn from_u8(v: u8) -> Result<Self, ParserErrors> {
        match v {
            0 => Ok(Operation::Deposit),
            1 => Ok(Operation::Transfer),
            2 => Ok(Operation::Withdrawal),
            _ => Err(ParserErrors::InvalidOperation(v.to_string())),
        }
    }

    fn to_u8(&self) -> u8 {
        match self {
            Self::Deposit => 0,
            Self::Transfer => 1,
            Self::Withdrawal => 2,
        }
    }
}

/// Parses a string into an [`Operation`] enum.
///
/// # Accepted values
/// - `"deposit"` → `Operation::Deposit`  
/// - `"transfer"` → `Operation::Transfer`  
/// - `"withdrawal"` → `Operation::Withdrawal`  
impl FromStr for Operation {
    type Err = ParserErrors;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "deposit" => Ok(Operation::Deposit),
            "transfer" => Ok(Operation::Transfer),
            "withdrawal" => Ok(Operation::Withdrawal),
            _ => Err(ParserErrors::InvalidOperation(s.to_string())),
        }
    }
}

impl EnumEncoder for Status {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Success => "SUCCESS",
            Self::Failure => "FAILURE",
            Self::Pending => "PENDING",
        }
    }

    fn from_u8(v: u8) -> Result<Self, ParserErrors> {
        match v {
            0 => Ok(Status::Success),
            1 => Ok(Status::Failure),
            2 => Ok(Status::Pending),
            _ => Err(ParserErrors::InvalidStatus(v.to_string())),
        }
    }

    fn to_u8(&self) -> u8 {
        match self {
            Self::Success => 0,
            Self::Failure => 1,
            Self::Pending => 2,
        }
    }
}

/// Parses a string into a [`Status`] enum.
///
/// # Accepted values
/// - `"success"` → `Status::Success`  
/// - `"failure"` → `Status::Failure`  
/// - `"pending"` → `Status::Pending` 
impl FromStr for Status {
    type Err = ParserErrors;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "success" => Ok(Self::Success),
            "failure" => Ok(Self::Failure),
            "pending" => Ok(Self::Pending),
            _ => Err(ParserErrors::InvalidStatus(s.to_string())),
        }
    }
}


/// Represents a single transaction record.
///
/// A `Record` contains all essential fields describing a financial
/// operation: transaction ID, sender and receiver IDs, amount,
/// status, description, timestamp, and operation type.
#[derive(Debug, PartialEq, Clone)]
pub struct Record {
    pub tx_id: u64,
    pub from_user_id: u64,
    pub to_user_id: u64,
    pub amount: i64,
    pub status: Status,
    pub description: String,
    pub timestamp: u64,
    pub tx_type: Operation,
}

/// A collection of transaction records with O(1) lookup by `tx_id`.
///
/// Internally, `Table` stores:
/// - a `Vec<Record>` containing the actual data,
/// - a `HashMap<u64, usize>` indexing transaction IDs to vector positions.
pub struct Table {
    data: Vec<Record>,
    indexing: HashMap<u64, usize>,
}

impl Table {
    /// Creates an empty `Table` with no records.
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            indexing: HashMap::new(),
        }
    }

    /// Inserts a new transaction record into the table.
    ///
    /// The record is appended to the internal vector, and its `tx_id` is
    /// inserted into the indexing map for O(1) lookup.
    pub fn add_record(&mut self, r: Record) {
        let tx_id = r.tx_id;
        self.data.push(r);
        self.indexing.insert(tx_id, self.len() - 1);
    }

    /// Returns a reference to a record at the given index.
    ///
    /// # Arguments
    /// * `idx` — index inside the internal vector.
    ///
    /// # Returns
    /// `Some(&Record)` if index is valid, otherwise `None`.
    pub fn get_record(&self, idx: usize) -> Option<&Record> {
        self.data.get(idx)
    }

    /// Attempts to find a record by its `tx_id` in O(1) time.
    ///
    /// This method first looks up the transaction ID in the internal
    /// `HashMap`, and if present, returns the corresponding record.
    ///
    /// # Complexity
    /// - HashMap lookup: O(1)
    /// - Vector indexing: O(1)
    pub fn find_transaction(&self, tx_id: &u64) -> Option<&Record> {
        match self.indexing.get(tx_id) {
            Some(index) => self.get_record(*index),
            None => None,
        }
    }

    /// Returns the number of stored records.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Returns `true` if the table contains no records.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

impl Deref for Table {
    type Target = Vec<Record>;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl DerefMut for Table {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

/// Allows iterating over a [`Table`] by reference.
///
/// This implementation enables the use of `for`-loops and iterator methods
/// directly on a reference to [`Table`].  
impl<'a> std::iter::IntoIterator for &'a Table {
    type Item = &'a Record;
    type IntoIter = std::slice::Iter<'a, Record>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::create_record;

    #[test]
    fn test_operation_as_str_method() {
        assert_eq!(Operation::Deposit.as_str(), "DEPOSIT");
        assert_eq!(Operation::Withdrawal.as_str(), "WITHDRAWAL");
        assert_eq!(Operation::Transfer.as_str(), "TRANSFER");
    }

    #[test]
    fn test_operation_to_u8_method() {
        assert_eq!(Operation::Deposit.to_u8(), 0);
        assert_eq!(Operation::Transfer.to_u8(), 1);
        assert_eq!(Operation::Withdrawal.to_u8(), 2);
    }

    #[test]
    fn test_operation_from_u8_method() -> Result<(), ParserErrors> {
        assert_eq!(Operation::from_u8(0)?, Operation::Deposit);
        assert_eq!(Operation::from_u8(1)?, Operation::Transfer);
        assert_eq!(Operation::from_u8(2)?, Operation::Withdrawal);
        Ok(())
    }

    #[test]
    fn test_operation_from_str_method() -> Result<(), ParserErrors> {
        assert_eq!(Operation::from_str("DEPOSIT")?, Operation::Deposit);
        assert_eq!(Operation::from_str("TRANSFER")?, Operation::Transfer);
        assert_eq!(Operation::from_str("WITHDRAWAL")?, Operation::Withdrawal);
        Ok(())
    }

    #[test]
    fn test_status_as_str_method() {
        assert_eq!(Status::Success.as_str(), "SUCCESS");
        assert_eq!(Status::Failure.as_str(), "FAILURE");
        assert_eq!(Status::Pending.as_str(), "PENDING");
    }

    #[test]
    fn test_status_to_u8_method() {
        assert_eq!(Status::Success.to_u8(), 0);
        assert_eq!(Status::Failure.to_u8(), 1);
        assert_eq!(Status::Pending.to_u8(), 2);
    }

    #[test]
    fn test_status_from_u8_method() -> Result<(), ParserErrors> {
        assert_eq!(Status::from_u8(0)?, Status::Success);
        assert_eq!(Status::from_u8(1)?, Status::Failure);
        assert_eq!(Status::from_u8(2)?, Status::Pending);
        Ok(())
    }

    #[test]
    fn test_status_from_str_method() -> Result<(), ParserErrors> {
        assert_eq!(Status::from_str("SUCCESS")?, Status::Success);
        assert_eq!(Status::from_str("FAILURE")?, Status::Failure);
        assert_eq!(Status::from_str("PENDING")?, Status::Pending);
        Ok(())
    }

    #[test]
    fn test_table_add_record_method() {
        let record = create_record();
        let mut table = Table::new();
        table.add_record(record);
        assert_eq!(table.len(), 1);
        match table.data.get(0) {
            Some(value) => assert_eq!(value.tx_id, 123),
            None => panic!("Data was not added to the vector, the entry with index 0 is missing"),
        }
    }

    #[test]
    fn test_table_get_record_method() {
        let record = create_record();
        let mut table = Table::new();
        table.add_record(record);

        let tx_id = table
            .get_record(0)
            .expect("Data was not added to the vector, the entry with index 0 is missing")
            .tx_id;
        assert_eq!(tx_id, 123);
    }

    #[test]
    fn test_table_len_method() {
        let record = create_record();
        let mut table = Table::new();
        table.add_record(record);
        assert_eq!(table.len(), 1);
    }

    #[test]
    fn test_table_is_empty_method() {
        let table = Table::new();
        assert_eq!(table.is_empty(), true);
    }

    #[test]
    fn test_table_find_transaction_method() {
        let mut table = Table::new();
        let record = create_record();
        table.add_record(record);
        for rec in &table {
            let tx_id = match table.find_transaction(&rec.tx_id) {
                Some(r) => r.tx_id,
                None => panic!("There is no transaction with such id: {}", rec.tx_id),
            };
            assert_eq!(rec.tx_id, tx_id);
        }
    }
}

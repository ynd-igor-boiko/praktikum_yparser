#![cfg(test)]

use crate::model::{Operation, Record, Status};

/// Helper function for tests that creates a sample `Record` instance.
pub(crate) fn create_record() -> Record {
    Record {
        tx_id: 123,
        from_user_id: 1,
        to_user_id: 2,
        amount: 100,
        status: Status::Success,
        description: String::from("Record number 1"),
        timestamp: 123456789,
        tx_type: Operation::Transfer,
    }
}

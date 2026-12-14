// Lesson section 08: Errors at boundaries: exit codes, HTTP, messages

use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
enum ApiError {
    NotFound { id: u32 },
    Invalid { field: &'static str, reason: String },
    Storage(io::Error),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::NotFound { id } => write!(f, "user {id} not found"),
            ApiError::Invalid { field, reason } => write!(f, "invalid `{field}`: {reason}"),
            ApiError::Storage(_) => f.write_str("storage failure"),
        }
    }
}

impl Error for ApiError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ApiError::Storage(e) => Some(e),
            _ => None,
        }
    }
}

impl ApiError {
    fn status(&self) -> u16 {
        match self {
            ApiError::NotFound { .. } => 404,
            ApiError::Invalid { .. } => 422,
            ApiError::Storage(_) => 500,
        }
    }

    /// What the client may see. Server faults reveal nothing internal.
    fn public_message(&self) -> String {
        match self {
            ApiError::Storage(_) => "internal error".to_string(),
            other => other.to_string(),
        }
    }
}

fn get_user(id: u32) -> Result<String, ApiError> {
    match id {
        1 => Ok("ada".into()),
        0 => Err(ApiError::Invalid { field: "id", reason: "must be positive".into() }),
        7 => Err(ApiError::Storage(io::Error::other("/var/db/users.db: disk I/O error"))),
        _ => Err(ApiError::NotFound { id }),
    }
}

/// The boundary: turn a Result into (status, body), and log the details.
fn respond(request_id: u32, user_id: u32) -> (u16, String) {
    match get_user(user_id) {
        Ok(name) => (200, name),
        Err(e) => {
            let mut log = format!("req={request_id} status={} error={e}", e.status());
            let mut cur = e.source();
            while let Some(cause) = cur {
                log += &format!(": {cause}");
                cur = cause.source();
            }
            println!("LOG {log}");
            (e.status(), e.public_message())
        }
    }
}

fn main() {
    for (req, id) in [(100, 1), (101, 0), (102, 9), (103, 7)] {
        let (status, body) = respond(req, id);
        println!("HTTP {status} {body}");
    }
}

// expect-stdout:
// HTTP 200 ada
// LOG req=101 status=422 error=invalid `id`: must be positive
// HTTP 422 invalid `id`: must be positive
// LOG req=102 status=404 error=user 9 not found
// HTTP 404 user 9 not found
// LOG req=103 status=500 error=storage failure: /var/db/users.db: disk I/O error
// HTTP 500 internal error

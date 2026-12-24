//! The highest object number a System-B program defines, active or not.

use super::ImageError;
use crate::code::ProgramCode;
use rusqlite::Connection;

/// Highest object number over the program's static objects and every
/// module instance's objects (bound `BaseNumber` argument + local `@Number`).
///
/// Refuses a module object without `BaseNumber`, a base bound inside a
/// nested module or to a non-number, and a number above `u16::MAX`.
pub(crate) fn program_object_span(
    conn: &Connection,
    program_id: &str,
    code: &ProgramCode,
) -> Result<u16, ImageError> {
    let refuse = |why: String| ImageError::Unsupported {
        what: format!("SystemB object table span: {why}"),
    };
    let db = |e: rusqlite::Error| refuse(e.to_string());
    let mut objects = conn
        .prepare("SELECT id, number FROM com_object WHERE program_id = ?1 AND number IS NOT NULL")
        .map_err(db)?;
    let objects = objects
        .query_map([program_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })
        .map_err(db)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db)?;
    let mut bindings = conn
        .prepare(
            "SELECT module_def_id, value FROM dynamic_node \
             WHERE program_id = ?1 AND kind = 'NumericArg' AND ref_id = ?2",
        )
        .map_err(db)?;
    let module_prefix = format!("{program_id}_MD-");
    let mut highest = 0i64;
    for (id, number) in objects {
        let Some(base) = code.module_object_bases.get(&id) else {
            if id.starts_with(&module_prefix) {
                return Err(refuse(format!("module object {id} has no BaseNumber")));
            }
            highest = highest.max(number);
            continue;
        };
        let bound = bindings
            .query_map([program_id, base.as_str()], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
            })
            .map_err(db)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db)?;
        for (tree, value) in bound {
            if !tree.is_empty() {
                return Err(refuse(format!(
                    "{base} is bound inside nested module {tree}"
                )));
            }
            let value = value.unwrap_or_default();
            let value: i64 = value
                .parse()
                .map_err(|_| refuse(format!("{base} is bound to {value:?}")))?;
            highest = highest.max(value + number);
        }
    }
    u16::try_from(highest).map_err(|_| refuse(format!("object number {highest}")))
}

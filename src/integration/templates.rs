use ::laravel::container::Registrar;

use crate::iban::{format_electronic, format_print};

/// Registers the `iban` and `iban_electronic` filters for templates.
///
/// ```html
/// {{ account.iban|iban }}            {# TR33 0006 1005 1978 6457 8413 26 #}
/// {{ account.iban|iban_electronic }} {# TR330006100519786457841326 #}
/// ```
///
/// A value that is not a valid IBAN is printed unchanged, and a missing value prints nothing.
pub fn register(app: &mut Registrar) {
    app.views().minijinja(|environment| {
        environment.add_filter("iban", |value: Option<String>| {
            let value = value.unwrap_or_default();

            format_print(&value).unwrap_or(value)
        });
        environment.add_filter("iban_electronic", |value: Option<String>| {
            let value = value.unwrap_or_default();

            format_electronic(&value).unwrap_or(value)
        });
    });
}

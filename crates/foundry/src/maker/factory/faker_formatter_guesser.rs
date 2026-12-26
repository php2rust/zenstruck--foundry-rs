//! Port of `FakerFormatterGuesser`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/FakerFormatterGuesser.php

/// `FakerFormatterGuesser::guess($propertyName, $type, $length)`: guesses
/// a Faker formatter from the name of a property, when its type alone
/// would only give a meaningless value.
///
/// `property_type` is the PHP or Doctrine type of the property. Gives the
/// code of the default value.
#[must_use]
pub fn guess(property_name: &str, property_type: &str, length: Option<i64>) -> Option<String> {
    let name = property_name.to_lowercase().replace('_', "");

    let formatter = match property_type.to_lowercase().as_str() {
        "string" | "text" | "ascii_string" => string_formatter(&name, length),
        "float" | "decimal" => float_formatter(&name),
        _ => None,
    };

    formatter.map(|formatter| format!("self::faker()->{formatter}(),"))
}

fn string_formatter(name: &str, length: Option<i64>) -> Option<&'static str> {
    // each formatter comes with the length a column needs to store any of its values, whatever the locale
    let (formatter, min_length) = match name {
        "firstname" => ("firstName", 32),
        "lastname" => ("lastName", 50),
        "fullname" => ("name", 100),
        "username" | "login" => ("userName", 64),
        "email" | "emailaddress" => ("safeEmail", 100),
        "phone" | "phonenumber" | "telephone" => ("phoneNumber", 32),
        "job" | "jobtitle" => ("jobTitle", 100),
        "company" | "companyname" => ("company", 100),
        "address" => ("address", 255),
        "street" | "streetaddress" => ("streetAddress", 100),
        "city" | "cityname" | "town" => ("city", 64),
        "postcode" | "postalcode" | "zipcode" => ("postcode", 10),
        "country" | "countryname" => ("country", 100),
        "countrycode" if length == Some(3) => ("countryISOAlpha3", 3),
        "countrycode" => ("countryCode", 2),
        "currencycode" => ("currencyCode", 3),
        "language" | "languagecode" => ("languageCode", 2),
        "locale" => ("locale", 6),
        "timezone" => ("timezone", 32),
        "url" | "website" => ("url", 255),
        "slug" => ("slug", 255),
        "uuid" => ("uuid", 36),
        "color" | "colour" => ("hexColor", 7),
        "mimetype" => ("mimeType", 100),
        "description" | "summary" => ("text", 200),
        _ => return None,
    };

    length
        .is_none_or(|length| length >= min_length)
        .then_some(formatter)
}

fn float_formatter(name: &str) -> Option<&'static str> {
    match name {
        "latitude" | "lat" => Some("latitude"),
        "longitude" | "lng" | "lon" => Some("longitude"),
        _ => None,
    }
}

//! Port of `FakerFormatterGuesserTest`.
//!
//! Upstream: zenstruck/foundry tests/Unit/Maker/Factory/FakerFormatterGuesserTest.php

use php2rs_zenstruck_foundry::maker::factory::faker_formatter_guesser::guess;
use rstest::rstest;

use crate::kernel::reflected_classes::MAKERS;

#[rstest]
#[case("firstName", "firstName", "string", None)]
#[case("firstName", "first_name", "string", None)]
#[case("lastName", "lastName", "string", None)]
#[case("name", "fullName", "string", None)]
#[case("userName", "username", "string", None)]
#[case("userName", "login", "string", None)]
#[case("safeEmail", "email", "string", None)]
#[case("safeEmail", "emailAddress", "string", None)]
#[case("phoneNumber", "phone", "string", None)]
#[case("phoneNumber", "phoneNumber", "string", None)]
#[case("phoneNumber", "telephone", "string", None)]
#[case("jobTitle", "job", "string", None)]
#[case("jobTitle", "jobTitle", "string", None)]
#[case("company", "company", "string", None)]
#[case("company", "companyName", "string", None)]
#[case("address", "address", "string", None)]
#[case("streetAddress", "street", "string", None)]
#[case("streetAddress", "streetAddress", "string", None)]
#[case("city", "city", "string", None)]
#[case("city", "cityName", "string", None)]
#[case("city", "town", "string", None)]
#[case("postcode", "postcode", "string", None)]
#[case("postcode", "postalCode", "string", None)]
#[case("postcode", "zipCode", "string", None)]
#[case("country", "country", "string", None)]
#[case("country", "countryName", "string", None)]
#[case("countryCode", "countryCode", "string", None)]
#[case("currencyCode", "currencyCode", "string", None)]
#[case("languageCode", "language", "string", None)]
#[case("languageCode", "languageCode", "string", None)]
#[case("locale", "locale", "string", None)]
#[case("timezone", "timezone", "string", None)]
#[case("url", "url", "string", None)]
#[case("url", "website", "string", None)]
#[case("slug", "slug", "string", None)]
#[case("uuid", "uuid", "string", None)]
#[case("hexColor", "color", "string", None)]
#[case("hexColor", "colour", "string", None)]
#[case("mimeType", "mimeType", "string", None)]
#[case("text", "description", "string", None)]
#[case("text", "summary", "string", None)]
#[case("latitude", "latitude", "float", None)]
#[case("latitude", "lat", "float", None)]
#[case("longitude", "longitude", "float", None)]
#[case("longitude", "lng", "float", None)]
#[case("longitude", "lon", "float", None)]
#[case("safeEmail", "email", "STRING", Some(180))]
#[case("safeEmail", "email", "TEXT", None)]
#[case("safeEmail", "email", "ASCII_STRING", Some(255))]
#[case("uuid", "uuid", "STRING", Some(36))]
#[case("hexColor", "color", "STRING", Some(7))]
#[case("latitude", "latitude", "FLOAT", None)]
#[case("latitude", "latitude", "DECIMAL", None)]
#[case("countryCode", "countryCode", "STRING", Some(255))]
#[case("countryISOAlpha3", "countryCode", "STRING", Some(3))]
#[case("countryCode", "countryCode", "STRING", Some(2))]
fn it_guesses_an_existing_formatter_from_the_property_name(
    #[case] formatter: &str,
    #[case] property_name: &str,
    #[case] property_type: &str,
    #[case] length: Option<i64>,
) {
    assert_eq!(
        Some(format!("self::faker()->{formatter}(),")),
        guess(property_name, property_type, length)
    );
    // the generated code runs in PHP: PHP's Faker must have the formatter
    assert_eq!(Some(true), MAKERS["formatters"][formatter].as_bool());
}

#[rstest]
#[case::ambiguous_name("name", "string", None)]
#[case::currency_which_is_not_necessarily_a_code("currency", "string", None)]
#[case::unknown_name("prop1", "string", None)]
#[case::string_formatter_for_an_int("postcode", "int", None)]
#[case::string_formatter_for_a_float("email", "float", None)]
#[case::float_formatter_for_a_string("latitude", "string", None)]
#[case::uuid_mapped_to_a_uid_object("uuid", "UUID", None)]
#[case::column_too_short_for_a_first_name("firstName", "STRING", Some(10))]
#[case::column_too_short_for_a_full_name("fullName", "STRING", Some(50))]
#[case::column_too_short_for_a_uuid("uuid", "STRING", Some(32))]
#[case::column_too_short_for_a_country_name("country", "STRING", Some(50))]
#[case::country_which_is_not_assumed_to_be_a_code_in_a_short_column("country", "STRING", Some(2))]
#[case::column_too_short_for_a_country_code("countryCode", "STRING", Some(1))]
#[case::column_too_short_for_some_locales("locale", "STRING", Some(5))]
fn it_does_not_guess_a_formatter(
    #[case] property_name: &str,
    #[case] property_type: &str,
    #[case] length: Option<i64>,
) {
    assert_eq!(None, guess(property_name, property_type, length));
}

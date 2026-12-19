//! The requests of the `WebTestCase` tests.
//!
//! Upstream: none

use symfony_browser_kit::RequestOptions;
use symfony_framework_bundle::kernel_browser::KernelBrowserMethods as _;
use symfony_framework_bundle::test::web_test_assertions;
use symfony_framework_bundle::test::web_test_case::SharedClient;

/// `$client->request($method, $uri)`.
pub fn request(client: &SharedClient, method: &str, uri: &str) {
    client
        .with_mut(|client| client.request(method, uri, RequestOptions::default()))
        .unwrap_or_else(|e| panic!("{method} {uri}: {e}"));
}

/// `$client->xmlHttpRequest($method, $uri)`.
pub fn xml_http_request(client: &SharedClient, method: &str, uri: &str) {
    client
        .with_mut(|client| client.xml_http_request(method, uri, RequestOptions::default()))
        .unwrap_or_else(|e| panic!("{method} {uri}: {e}"));
}

/// `$client->catchExceptions(false)`.
pub fn do_not_catch_exceptions(client: &SharedClient) {
    client.with_mut(|client| client.catch_exceptions(false));
}

/// `self::assertResponseIsSuccessful()`.
#[track_caller]
pub fn assert_response_is_successful() {
    if let Err(e) = web_test_assertions::assert_response_is_successful("", None) {
        panic!("{e}");
    }
}

/// `$client->request('GET', $uri)` and
/// `self::assertResponseIsSuccessful()`.
#[track_caller]
pub fn get_successfully(client: &SharedClient, uri: &str) {
    request(client, "GET", uri);
    assert_response_is_successful();
}

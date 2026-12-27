use mockito::Server;
use ntfy_client::Client;
use ntfy_client::client::Authentication;
use ntfy_client::message::Message;

#[test]
fn send_unauthenticated_message() {
    let title = "Disk Space Utilization 90%".to_string();
    let content = "Disk utilization on disk sda1 has reached 90%".to_string();

    let mut server = Server::new();
    let mock = server
        .mock("POST", "/alerts")
        .match_header("title", title.as_str())
        .match_header("priority", "4")
        .match_header("markdown", "yes")
        .match_body(content.as_str())
        .create();

    let message = Message {
        title,
        priority: ntfy_client::message::Priority::High,
        markdown: true,
        content,
    };

    if let Err(e) = Client::new(&server.url(), None).send(&message, "alerts") {
        panic!("Sending resulted in error: {e}");
    }
    mock.assert();
}

#[test]
fn send_basic_authenticated_message() {
    let title = "Disk Space Utilization 90%".to_string();
    let content = "Disk utilization on disk sda1 has reached 90%".to_string();

    let authentication = "Basic YWxjaWRpdXM6cGFzc3dvcmQ=".to_string();

    let mut server = Server::new();
    let mock = server
        .mock("POST", "/alerts")
        .match_header("title", title.as_str())
        .match_header("priority", "4")
        .match_header("markdown", "yes")
        .match_header("Authorization", authentication.as_str())
        .match_body(content.as_str())
        .create();

    let message = Message {
        title,
        priority: ntfy_client::message::Priority::High,
        markdown: true,
        content,
    };

    if let Err(e) = Client::new(
        &server.url(),
        Some(Authentication::Credentials {
            username: "alcidius".to_string(),
            password: "password".to_string(),
        }),
    )
    .send(&message, "alerts") {
        panic!("Sending resulted in error: {e}");
    }
    mock.assert();
}

#[test]
fn send_bearer_authenticated_message() {
    let title = "Disk Space Utilization 90%".to_string();
    let content = "Disk utilization on disk sda1 has reached 90%".to_string();

    let authentication = "verylongtoken".to_string();

    let mut server = Server::new();
    let mock = server
        .mock("POST", "/alerts")
        .match_header("title", title.as_str())
        .match_header("priority", "4")
        .match_header("markdown", "yes")
        .match_header(
            "Authorization",
            format!("Bearer {}", authentication).as_str(),
        )
        .match_body(content.as_str())
        .create();

    let message = Message {
        title,
        priority: ntfy_client::message::Priority::High,
        markdown: true,
        content,
    };

    if let Err(e) = Client::new(&server.url(), Some(Authentication::Token(authentication)))
        .send(&message, "alerts") {
            panic!("Sending resulted in error: {e}");
        }
    mock.assert();


}

#[test]
fn redirects() {
    for status in [301, 302, 307, 308, 403, 500] {
        let mut server = Server::new();
        let _mock = server
            .mock("POST", "/alerts")
            .with_status(status)
            .with_header(
                "location",
                "https://dGhpc3dlYnNpdGVkb2Vzbm90ZXhpc3QK.com/alerts",
            )
            .create();

        let result = Client::new(&server.url(), None).send(&Message::default(), "alerts");
        assert!(result.is_err(), "HTTP {} was a success", status);
    }
}

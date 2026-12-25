//! Connecting AI assistants to an account, and everything that refuses or ends their access.

use app::actions::assistants;
use app::models::{Assistant, AssistantCode, Setting, User};
use app::testing::{
    ASSISTANT_CALLBACK, ASSISTANT_ID, activities, assistant_document, call_tool, connected_assistant,
    enable_assistants, last_activity, last_login_code, login_form, mcp, request_change, revert_link,
};
use laravel::http::client;
use laravel::http::client::reqwest::Url;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const VERIFIER: &str = "a-secret-that-only-the-assistant-knows-0123456789";
/// The SHA-256 hash of [`VERIFIER`].
const CHALLENGE: &str = "7ufBnj0OFjQw-VmE4F7YX5EhwQSyrVjIgczKocfp_Cg";

/// The approval page for a request like that of [`assistant_document`], but for `changes`: another value, or none.
fn approval(app: &Application, changes: &[(&str, Option<&str>)]) -> String {
    let resource = resource(app);
    let mut query = vec![
        ("response_type", "code"),
        ("client_id", ASSISTANT_ID),
        ("redirect_uri", ASSISTANT_CALLBACK),
        ("code_challenge", CHALLENGE),
        ("code_challenge_method", "S256"),
        ("resource", &resource),
        ("state", "its state"),
    ];
    for (name, value) in changes {
        query.retain(|(existing, _)| existing != name);
        query.extend(value.map(|value| (*name, value)));
    }
    let url = Url::parse_with_params("https://omnia.test/oauth/authorize", query).expect("an address");

    format!("{}?{}", url.path(), url.query().unwrap_or_default())
}

fn resource(app: &Application) -> String {
    format!("{}/mcp", app.config().app.url.trim_end_matches('/'))
}

/// A parameter of the address that `response` sends back to.
fn sent_back(response: &TestResponse, name: &str) -> Option<String> {
    let address = Url::parse(response.header("location")?).expect("an address");

    address
        .query_pairs()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
}

/// Approve the assistant as `user`, and return its code.
async fn approve(app: &Application, user: &User, can_write: bool) -> String {
    let response = app
        .post(approval(app, &[]))
        .acting_as(user)
        .form(json!({ "approved": true, "can_write": can_write }))
        .await;

    sent_back(&response, "code").expect("a code")
}

/// Exchange a code, with `changes` to what is sent.
async fn exchange(app: &Application, code: &str, changes: &[(&str, &str)]) -> TestResponse {
    let resource = resource(app);
    let mut form = vec![
        ("grant_type", "authorization_code"),
        ("client_id", ASSISTANT_ID),
        ("redirect_uri", ASSISTANT_CALLBACK),
        ("resource", &resource),
        ("code", code),
        ("code_verifier", VERIFIER),
    ];
    for change in changes {
        form.retain(|(name, _)| *name != change.0);
        form.push(*change);
    }

    app.post("/oauth/token").form(form).await
}

async fn renew(app: &Application, refresh_token: &str) -> TestResponse {
    app.post("/oauth/token")
        .form([
            ("grant_type", "refresh_token"),
            ("client_id", ASSISTANT_ID),
            ("refresh_token", refresh_token),
        ])
        .await
}

fn token(response: &TestResponse, name: &str) -> String {
    response.assert_ok().json()[name].as_str().expect("a token").to_owned()
}

/// The status of a message with `token`.
async fn status(app: &Application, token: &str) -> u16 {
    mcp(app, token, "tools/list", json!({})).await.status().as_u16()
}

#[laravel::test]
async fn only_signed_in_users_learn_that_assistants_are_on(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("hasAssistants", true);
    app.get("/login").await.assert_inertia().equals("hasAssistants", false);

    Ok(())
}

#[laravel::test]
async fn assistants_are_off_until_turned_on(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, token) = connected_assistant(&user, true).await?;
    assert!(!Setting::current().await?.assistants_enabled);

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("hasAssistants", false);
    for page in ["/assistants", "/oauth/authorize"] {
        app.get(page).acting_as(&user).await.assert_not_found();
        app.get(page).await.assert_not_found();
    }
    for address in [
        "/.well-known/oauth-protected-resource",
        "/.well-known/oauth-protected-resource/mcp",
        "/.well-known/oauth-authorization-server",
    ] {
        app.get(address).await.assert_not_found();
    }
    app.post("/oauth/token").await.assert_not_found();
    assert_eq!(status(&app, &token).await, 404);

    Ok(())
}

#[laravel::test]
async fn turning_them_off_locks_them_out_and_back_on_lets_them_in(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (_, token) = connected_assistant(&admin, false).await?;
    let turn = async |enabled: bool| {
        app.put("/settings/assistants")
            .acting_as(&admin)
            .json(json!({ "enabled": enabled }))
            .await
            .assert_redirect_to("/settings");
    };

    turn(true).await;
    assert_eq!(status(&app, &token).await, 200);
    turn(false).await;
    assert_eq!(status(&app, &token).await, 404);
    turn(true).await;
    assert_eq!(status(&app, &token).await, 200);

    let entry = last_activity().await?;
    assert_eq!(entry.log_name.as_deref(), Some("settings"));
    assert_eq!(
        entry.attribute_changes,
        json!({ "attributes": { "assistants_enabled": true }, "old": { "assistants_enabled": false } })
    );

    Ok(())
}

#[laravel::test]
async fn only_those_who_manage_the_settings_turn_them_on(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/assistants")
        .acting_as(&user)
        .json(json!({ "enabled": true }))
        .await
        .assert_forbidden();
    assert!(!Setting::current().await?.assistants_enabled);

    Ok(())
}

#[laravel::test]
async fn an_assistant_finds_how_to_connect_from_the_address_alone(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let origin = app.config().app.url.trim_end_matches('/').to_owned();

    let refused = app.post("/mcp").json(json!({})).await;
    refused.assert_unauthorized();
    let challenge = refused.header("www-authenticate").expect("a challenge");
    assert!(challenge.starts_with("Bearer "));
    let document = format!("{origin}/.well-known/oauth-protected-resource/mcp");
    assert!(challenge.contains(&format!(r#"resource_metadata="{document}""#)));

    for path in ["", "/mcp"] {
        app.get(format!("/.well-known/oauth-protected-resource{path}"))
            .await
            .assert_ok()
            .assert_json(json!({ "resource": resource(&app), "authorization_servers": [origin] }));
    }
    app.get("/.well-known/oauth-authorization-server")
        .await
        .assert_ok()
        .assert_json(json!({
            "issuer": origin,
            "authorization_endpoint": format!("{origin}/oauth/authorize"),
            "token_endpoint": format!("{origin}/oauth/token"),
            "code_challenge_methods_supported": ["S256"],
            "client_id_metadata_document_supported": true,
        }));

    Ok(())
}

#[laravel::test]
async fn a_signed_out_user_signs_in_then_gets_the_approval_page(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let mail = mail::fake();
    // Setup is done.
    let user = User::factory().admin().create().await?;
    let page = approval(&app, &[]);

    let visitor = app.get(&page).await;
    visitor.assert_redirect_to("/login");
    let requested = app
        .post("/login/code")
        .with_cookies_from(&visitor)
        .form(&login_form(&app, &user.email).await)
        .await;
    let signed_in = app
        .post("/login")
        .with_cookies_from(&requested)
        .form([("code", last_login_code(&mail))])
        .await;

    signed_in.assert_redirect_to(&page);

    Ok(())
}

#[laravel::test]
async fn the_approval_page_names_the_assistant_and_its_site(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;

    app.get(approval(&app, &[]))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_header("x-frame-options", "DENY")
        .assert_inertia()
        .component("Assistants/Authorize")
        .equals("name", "Claude")
        .equals("site", "assistant.example");

    // An application on the user's computer has any port.
    let local = [("redirect_uri", Some("http://localhost:51234/callback"))];
    app.get(approval(&app, &local))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("site", json!(null));

    Ok(())
}

#[laravel::test]
async fn an_approved_assistant_reads_the_collection(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;

    let approved = app
        .post(approval(&app, &[]))
        .acting_as(&user)
        .form(json!({ "approved": true }))
        .await;
    assert!(
        approved
            .header("location")
            .expect("an address")
            .starts_with(ASSISTANT_CALLBACK)
    );
    assert_eq!(sent_back(&approved, "state").as_deref(), Some("its state"));
    assert_eq!(
        sent_back(&approved, "iss").as_deref(),
        Some(app.config().app.url.trim_end_matches('/'))
    );

    let code = sent_back(&approved, "code").expect("a code");
    let tokens = exchange(&app, &code, &[]).await;
    tokens
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json(json!({
            "token_type": "Bearer",
            "expires_in": 3600,
            "scope": "read",
        }));
    let access = token(&tokens, "access_token");
    call_tool(&app, &access, "list_types", json!({}))
        .await
        .expect("the types");

    // Nothing that was sent is kept as it is.
    let assistant = Assistant::query().first_or_fail().await?;
    let refresh = token(&tokens, "refresh_token");
    let (family, secret) = refresh.split_once('.').expect("two parts");
    for sent in [&access, family, secret] {
        for kept in [
            &assistant.hashed_access_token,
            &assistant.hashed_refresh_family,
            &assistant.hashed_refresh_token,
        ] {
            assert_ne!(kept, sent);
        }
    }

    let entry = last_activity().await?;
    assert_eq!(entry.event.as_deref(), Some("assistant_connected"));
    assert_eq!(entry.log_name.as_deref(), Some("security"));
    assert_eq!(entry.causer_id.as_deref(), Some(user.id.to_string().as_str()));
    assert_eq!(entry.properties, json!({ "name": "Claude", "can_write": false }));

    Ok(())
}

#[laravel::test]
async fn leaving_from_the_page_takes_a_full_visit(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;

    let response = app
        .post(approval(&app, &[]))
        .acting_as(&user)
        .header("x-inertia", "true")
        .json(json!({ "approved": true }))
        .await;

    response.assert_status(409);
    let address = response.header("x-inertia-location").expect("an address");
    assert!(address.starts_with(ASSISTANT_CALLBACK));

    Ok(())
}

#[laravel::test]
async fn cancelling_gives_no_access(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;

    let response = app
        .post(approval(&app, &[]))
        .acting_as(&user)
        .form(json!({ "approved": false, "can_write": true }))
        .await;

    assert!(
        response
            .header("location")
            .expect("an address")
            .starts_with(ASSISTANT_CALLBACK)
    );
    assert_eq!(sent_back(&response, "error").as_deref(), Some("access_denied"));
    assert_eq!(sent_back(&response, "code"), None);
    app.assert_database_count("assistant_codes", 0).await;

    Ok(())
}

#[laravel::test]
async fn nobody_is_sent_to_an_address_that_the_document_does_not_name(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;

    for foreign in [
        "https://evil.example/callback",
        "https://assistant.example/callback/other",
        "https://assistant.example:444/callback",
        "http://localhost:51234/other",
        "http://evil.example/callback",
        "javascript:alert(1)",
        "",
    ] {
        let page = approval(&app, &[("redirect_uri", Some(foreign))]);
        let opened = app.get(&page).acting_as(&user).await;
        opened
            .assert_status(400)
            .assert_header_missing("location")
            .assert_inertia()
            .equals("problem", "assistants.foreign_address");
        app.post(&page)
            .acting_as(&user)
            .form(json!({ "approved": true }))
            .await
            .assert_status(400)
            .assert_header_missing("location");
    }
    app.assert_database_count("assistant_codes", 0).await;

    Ok(())
}

#[laravel::test]
async fn an_assistant_without_a_right_document_is_refused(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let other = "https://other.example/client.json";
    let _http = client::fake()
        // It says to be another one.
        .with(
            other,
            json!({ "client_id": ASSISTANT_ID, "client_name": "Claude", "redirect_uris": [ASSISTANT_CALLBACK] }),
        )
        .with("https://broken.example/*", "not a document")
        .with("https://gone.example/*", 404)
        .with(
            "https://large.example/*",
            client::response().body(format!("{{\"client_name\":\"{}\"}}", "a".repeat(70_000))),
        )
        .with(
            "https://moved.example/*",
            client::response()
                .status(302)
                .header("location", "https://127.0.0.1/client.json"),
        )
        .prevent_stray_requests();
    let user = User::factory().admin().create().await?;

    for id in [
        other,
        "https://broken.example/client.json",
        "https://gone.example/client.json",
        "https://large.example/client.json",
        "https://moved.example/client.json",
        "https://127.0.0.1/client.json",
        "https://192.168.1.1/client.json",
        "https://[::1]/client.json",
        "http://assistant.example/client.json",
        "https://assistant.example",
        "claude",
    ] {
        app.get(approval(&app, &[("client_id", Some(id))]))
            .acting_as(&user)
            .await
            .assert_status(400)
            .assert_header_missing("location")
            .assert_inertia()
            .equals("problem", "assistants.unknown_assistant");
    }

    Ok(())
}

#[laravel::test]
async fn a_request_without_pkce_or_for_another_server_goes_back_with_an_error(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;

    for (change, error) in [
        (("code_challenge", None), "invalid_request"),
        (("code_challenge", Some("short")), "invalid_request"),
        (("code_challenge_method", None), "invalid_request"),
        (("code_challenge_method", Some("plain")), "invalid_request"),
        (("resource", None), "invalid_target"),
        (("resource", Some("https://other.example/mcp")), "invalid_target"),
        (("response_type", Some("token")), "unsupported_response_type"),
    ] {
        let page = approval(&app, &[change]);
        for response in [
            app.get(&page).acting_as(&user).await,
            app.post(&page).acting_as(&user).form(json!({ "approved": true })).await,
        ] {
            assert!(
                response
                    .header("location")
                    .expect("an address")
                    .starts_with(ASSISTANT_CALLBACK)
            );
            assert_eq!(sent_back(&response, "error").as_deref(), Some(error), "{change:?}");
        }
    }
    app.assert_database_count("assistant_codes", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_code_works_once_and_only_with_all_that_it_was_asked_with(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;
    let code = approve(&app, &user, false).await;

    for (change, error) in [
        (
            ("code_verifier", "another-secret-0123456789-0123456789-0123456789"),
            "invalid_grant",
        ),
        (("code_verifier", ""), "invalid_request"),
        (("client_id", "https://other.example/client.json"), "invalid_grant"),
        (("redirect_uri", "http://localhost:51234/callback"), "invalid_grant"),
        (("resource", "https://other.example/mcp"), "invalid_target"),
        (("code", "another"), "invalid_grant"),
        (("grant_type", "password"), "unsupported_grant_type"),
    ] {
        exchange(&app, &code, &[change])
            .await
            .assert_status(400)
            .assert_json(json!({ "error": error }));
    }

    exchange(&app, &code, &[]).await.assert_ok();
    exchange(&app, &code, &[])
        .await
        .assert_status(400)
        .assert_json(json!({ "error": "invalid_grant" }));
    app.assert_database_count("assistants", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_code_expires_after_ten_minutes(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;
    let code = approve(&app, &user, false).await;

    app.travel(11.minutes());

    exchange(&app, &code, &[])
        .await
        .assert_status(400)
        .assert_json(json!({ "error": "invalid_grant" }));

    Ok(())
}

#[laravel::test]
async fn an_access_token_works_for_an_hour_then_is_renewed(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;
    let first = exchange(&app, &approve(&app, &user, true).await, &[]).await;
    let access = token(&first, "access_token");

    app.travel(59.minutes());
    assert_eq!(status(&app, &access).await, 200);
    app.travel(2.minutes());
    let expired = mcp(&app, &access, "tools/list", json!({})).await;
    expired.assert_unauthorized();
    assert!(
        expired
            .header("www-authenticate")
            .is_some_and(|challenge| challenge.contains("invalid_token"))
    );

    let second = renew(&app, &token(&first, "refresh_token")).await;
    second.assert_json(json!({ "scope": "read write" }));
    assert_eq!(status(&app, &token(&second, "access_token")).await, 200);
    assert_eq!(status(&app, &access).await, 401);

    Ok(())
}

#[laravel::test]
async fn a_refresh_token_used_again_ends_the_connection(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;
    let first = exchange(&app, &approve(&app, &user, false).await, &[]).await;
    let second = renew(&app, &token(&first, "refresh_token")).await;
    let third = renew(&app, &token(&second, "refresh_token")).await;
    assert_eq!(status(&app, &token(&third, "access_token")).await, 200);

    // Someone else's guess ends nothing.
    renew(&app, "a.guess").await.assert_status(400);
    renew(&app, "a guess").await.assert_status(400);
    app.assert_database_count("assistants", 1).await;

    // Any old one, not only the last.
    renew(&app, &token(&first, "refresh_token"))
        .await
        .assert_status(400)
        .assert_json(json!({ "error": "invalid_grant" }));

    assert_eq!(status(&app, &token(&third, "access_token")).await, 401);
    renew(&app, &token(&third, "refresh_token")).await.assert_status(400);
    app.assert_database_count("assistants", 0).await;
    let entry = last_activity().await?;
    assert_eq!(entry.event.as_deref(), Some("assistant_disconnected"));
    assert_eq!(entry.properties["reason"], "token_reused");
    assert_eq!(entry.causer_id.as_deref(), Some(user.id.to_string().as_str()));

    Ok(())
}

#[laravel::test]
async fn the_page_lists_the_assistants_of_the_user_only(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let [ada, grace] = [User::factory().admin().create().await?, User::factory().create().await?];
    app.get("/assistants")
        .acting_as(&ada)
        .await
        .assert_inertia()
        .component("Assistants/Index")
        .equals("address", resource(&app))
        .equals("assistants", json!([]));

    connected_assistant(&grace, true).await?;
    let (first, token) = connected_assistant(&ada, false).await?;
    app.travel(5.minutes());
    let (second, _) = connected_assistant(&ada, true).await?;
    let listed = async || -> Vec<Value> {
        let response = app.get("/assistants").acting_as(&ada).await;
        response
            .assert_inertia()
            .prop("assistants")
            .and_then(|assistants| assistants.as_array().cloned())
            .expect("a list")
    };

    let assistants = listed().await;
    assert_eq!(assistants.len(), 2);
    assert_eq!(assistants[0]["id"], json!(second.id));
    assert_eq!(assistants[0]["can_write"], true);
    assert_eq!(assistants[1]["id"], json!(first.id));
    let fields: Vec<&String> = assistants[0].as_object().expect("an object").keys().collect();
    assert!(
        fields
            .iter()
            .all(|field| !field.contains("hashed") && !field.contains("token"))
    );

    // Its use brings it first.
    app.travel(5.minutes());
    assert_eq!(status(&app, &token).await, 200);
    assert_eq!(listed().await[0]["id"], json!(first.id));

    Ok(())
}

#[laravel::test]
async fn disconnecting_ends_the_access_at_once(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let [ada, grace] = [User::factory().admin().create().await?, User::factory().create().await?];
    let (assistant, token) = connected_assistant(&ada, true).await?;
    let address = format!("/assistants/{}", assistant.id);

    app.delete(&address).acting_as(&grace).await.assert_not_found();
    assert_eq!(status(&app, &token).await, 200);

    app.delete(&address)
        .acting_as(&ada)
        .await
        .assert_redirect_to("/assistants");
    assert_eq!(status(&app, &token).await, 401);
    let entry = last_activity().await?;
    assert_eq!(entry.event.as_deref(), Some("assistant_disconnected"));
    assert_eq!(entry.causer_id.as_deref(), Some(ada.id.to_string().as_str()));
    assert_eq!(entry.properties, json!({ "name": "Claude", "can_write": true }));

    Ok(())
}

#[laravel::test]
async fn an_assistant_unused_for_ninety_days_is_disconnected(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;
    let unused = exchange(&app, &approve(&app, &user, false).await, &[]).await;
    app.travel(89.days());
    let used = renew(&app, &token(&unused, "refresh_token")).await;
    used.assert_ok();

    app.travel(89.days());
    assistants::prune().await?;
    app.assert_database_count("assistants", 1).await;

    app.travel(1.day());
    renew(&app, &token(&used, "refresh_token")).await.assert_status(400);
    app.get("/assistants")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("assistants", json!([]));
    assistants::prune().await?;
    app.assert_database_count("assistants", 0).await;
    let entry = last_activity().await?;
    assert_eq!(entry.causer_type.as_deref(), Some("console"));
    assert_eq!(entry.properties["reason"], "unused");
    assert_eq!(entry.properties["user"], user.name);

    Ok(())
}

#[laravel::test]
async fn pruning_deletes_the_codes_that_expired(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;
    approve(&app, &user, false).await;

    assistants::prune().await?;
    app.assert_database_count("assistant_codes", 1).await;
    app.travel(11.minutes());
    assistants::prune().await?;
    app.assert_database_count("assistant_codes", 0).await;

    Ok(())
}

#[laravel::test]
async fn an_email_change_by_link_or_its_reversion_disconnects_every_assistant(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let mail = mail::fake();
    let [ada, grace] = [User::factory().admin().create().await?, User::factory().create().await?];
    let (_, hers) = connected_assistant(&grace, false).await?;
    let (_, token) = connected_assistant(&ada, false).await?;
    // About to connect.
    let code = approve(&app, &ada, true).await;

    let link = request_change(&app, &mail, &ada, "new@example.com").await;
    let revert = revert_link(&mail);
    assert_eq!(status(&app, &token).await, 200);
    app.post(&link).await.assert_redirect();
    assert_eq!(status(&app, &token).await, 401);
    exchange(&app, &code, &[]).await.assert_status(400);

    let ada = User::find_or_fail(ada.id).await?;
    let (_, token) = connected_assistant(&ada, false).await?;
    app.post(&revert).await.assert_redirect();
    assert_eq!(status(&app, &token).await, 401);
    assert_eq!(status(&app, &hers).await, 200);

    Ok(())
}

#[laravel::test]
async fn an_email_changed_from_the_console_disconnects_every_assistant(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let user = create!(User::factory() { email: "ada@example.com" }).await?;
    let (_, token) = connected_assistant(&user, false).await?;

    app::actions::email_changes::replace("ada@example.com", "new@example.com")
        .await?
        .expect("another email");

    assert_eq!(status(&app, &token).await, 401);

    Ok(())
}

#[laravel::test]
async fn an_approval_under_way_when_the_user_changes_gives_no_code(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let _http = assistant_document();
    let user = User::factory().admin().create().await?;
    let mut changed = user.clone();
    app.travel(1.second());
    update!(changed {
        email: "new@example.com"
    })
    .await?;

    let response = app
        .post(approval(&app, &[]))
        .acting_as(&user)
        .form(json!({ "approved": true }))
        .await;

    assert_eq!(sent_back(&response, "code"), None);
    assert_eq!(AssistantCode::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_user_makes_a_limited_number_of_messages_a_minute(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let user = User::factory().create().await?;
    let (_, token) = connected_assistant(&user, false).await?;
    app.freeze_time();

    for _ in 0..120 {
        assert_eq!(status(&app, &token).await, 200);
    }
    assert_eq!(status(&app, &token).await, 429);

    Ok(())
}

#[laravel::test]
async fn a_page_of_another_site_cannot_use_a_token(app: Application) -> laravel::Result<()> {
    enable_assistants().await?;
    let user = User::factory().create().await?;
    let (_, token) = connected_assistant(&user, false).await?;

    for (origin, status) in [(app.config().app.url.as_str(), 200), ("https://evil.example", 403)] {
        app.post("/mcp")
            .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {} }))
            .header("authorization", format!("Bearer {token}"))
            .header("accept", "application/json, text/event-stream")
            .header("origin", origin)
            .await
            .assert_status(status);
    }

    Ok(())
}

#[laravel::test]
async fn deleting_a_user_deletes_what_they_connected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    connected_assistant(&user, false).await?;

    user.delete().await?;

    app.assert_database_count("assistants", 0).await;
    assert!(
        activities()
            .await?
            .iter()
            .all(|entry| entry.event.as_deref() != Some("assistant_connected"))
    );

    Ok(())
}

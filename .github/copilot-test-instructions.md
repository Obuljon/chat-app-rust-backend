# Test Generation Instructions — Rust + Actix-web

Generate tests following the test pyramid principle:

- ~70–80% unit tests  
- ~15–25% integration / component tests  
- ~5–10% end-to-end / API black-box tests

## Rust (Actix-web) Backend

### General Rules

- Use **#[tokio::test]** for async tests  
- Prefer **table-driven tests** (parametrized) when there are multiple cases  
- Follow **Arrange → Act → Assert** pattern  
- Test **happy path + error paths + edge cases**  
- Use **meaningful test names** that describe behavior  
- No test interdependence  
- Aim for **≥ 80–85%** line coverage (enforced in CI if possible)  
- Use **tracing** / **log** output only in integration tests (never in unit tests)  
- Avoid **.unwrap()** / **.expect()** in test assertions — use proper error matching

### Recommended Crates

| Maqsad                          | Crate tavsiyasi                              | Izoh                                      |
|-------------------------------|-----------------------------------------------|-------------------------------------------|
| Unit & async testing          | tokio::test                                   | asosiy test macro                         |
| Assertions & mocks            | rstest + pretty_assertions                    | table-driven + chiroyli diff              |
| Mocking                       | mockall (agar kerak bo'lsa)                   | trait mocking uchun                       |
| HTTP testing                  | actix_web::test                               | TestRequest, TestServer                   |
| Integration / DB testing      | testcontainers-rs + sqlx::testing             | real PostgreSQL / Redis container         |
| Error matching                | anyhow + thiserror + assert_matches           | pattern matching bilan xato tekshirish    |
| JSON snapshot / response      | insta + serde_json                            | snapshot testing uchun                    |

### Test turlari va misollar

#### 1. Unit test (service / repository / utils)

```rust
#[rstest]
#[case("valid@email.com", true)]
#[case("invalid", false)]
#[case("", false)]
fn test_email_validation(#[case] input: &str, #[case] should_be_valid: bool) {
    let result = validate_email(input);
    assert_eq!(result.is_ok(), should_be_valid);
}
```

### Handler unit test (actix_web::test)
```rust
#[actix_web::test]
async fn test_create_user_success() {
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(AppState { ... }))
            .service(create_user)
    ).await;

    let req = test::TestRequest::post()
        .uri("/users")
        .set_json(json!({
            "email": "test@example.com",
            "password": "StrongPass123!",
            "role": "user"
        }))
        .to_request();

    let resp: HttpResponse = test::call_service(&app, req).await;

    assert_eq!(resp.status(), StatusCode::OK);

    let body: ApiResponse<UserDto> = test::read_body_json(resp).await;
    assert!(body.success);
    assert_eq!(body.data.unwrap().email, "test@example.com");
}
```

### Integration test with real database (testcontainers)
```rust
#[tokio::test]
async fn integration_create_and_get_user() {
    let postgres = PostgresContainer::default().start().await.unwrap();
    let pool = sqlx::PgPool::connect(&postgres.connection_string())
        .await
        .unwrap();

    // migrations.run(&pool).await.unwrap();

    let state = AppState::new(pool, ...);
    let app = test::init_service(create_app(state)).await;

    // create
    let create_resp = test::TestRequest::post()
        .uri("/users")
        .set_json(json!({"email": "alice@example.com", ...}))
        .to_request();

    let create_body: ApiResponse<UserDto> = test::read_body_json(
        test::call_service(&app, create_resp).await
    ).await;

    let user_id = create_body.data.unwrap().id;

    // get
    let get_resp = test::TestRequest::get()
        .uri(&format!("/users/{}", user_id))
        .to_request();

    let get_body: ApiResponse<UserDto> = test::read_body_json(
        test::call_service(&app, get_resp).await
    ).await;

    assert_eq!(get_body.data.unwrap().email, "alice@example.com");
}
```
### Redis / cache bilan test

```rust
#[tokio::test]
async fn test_user_cached_after_create() {
    let redis = RedisContainer::default().start().await.unwrap();
    let client = redis::Client::open(redis.connection_string()).unwrap();

    let state = AppState { redis: client, ... };

    // create user → cache set bo'lishi kerak
    // keyin get qilganda DB ga bormasdan cache dan qaytishi kerak
}
```

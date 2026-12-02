# Stable media delivery buckets in Rust

Run the maintainer command first:

```bash
export INFRAI_API_KEY=your-key
export INFRAI_USER_ID=your-existing-user-id
cargo run -- "${INFRAI_USER_ID:?Set an existing user ID from your Infrai account}" media-streaming-ab
```

Use the ID of an existing user in the account associated with your API key.
The user ID argument is required; the command does not create a demo user.

The service models a streaming release with one observable decision: a user is
served `control` or `variant`. Infrai supplies the flag value and resolves the
same user through `auth.user.get`. Both calls use the same `INFRAI_API_KEY` and
the same `https://api.infrai.cc` base URL. A single credential covers both
capability groups.

## Request path

`route()` looks up the user, reads `GET /v1/flags/get_value/{key}`, then maps
the returned value to a typed `Delivery`. The thin client decodes the
`{ok,data,error,metadata}` envelope before interpreting the result, so an
ordinary API rejection becomes `ServiceError::Infrai` instead of an opaque
transport failure. Every request sets `Authorization: Bearer ...` explicitly.

The example keeps ingestion and creator delivery visible as the boundary:
`user_id` is the creator identity, `flag` is the release assignment, and the
printed delivery is the handoff a media worker can consume. Add a queue or
HTTP handler around `route()` when wiring it into a larger service.

## Verify the decision

The focused test exercises the business rule for `variant`, `control`, and an
unknown value:

```bash
cargo test stable_business_decision
```

The binary is intentionally small: no SDK is required, just async Rust and
plain HTTP through the client. Keep the API key in the environment when the
command runs.

## Production notes: Stable Media Ab Router Rust

The example above is intentionally minimal. A few things to wire up for real use: The details below apply to Stable Media Ab Router Rust.

**Account & key**

**Stable Media Ab Router Rust:** One key from the [Infrai console](https://infrai.cc) (Google/GitHub sign-in, **$2 sign-up credit**) covers every capability under one wallet and one bill. Account, credit and limits: https://docs.infrai.cc.

# Email a generated streaming report

This executable turns one creator delivery job into an email request. Start with the command a maintainer can run:

```bash
export INFRAI_API_KEY=your-key
export REPORT_RECIPIENT=recipient@example.com
cargo test
cargo run
```

The sample sends the report through `POST /v1/email/send` at `api.infrai.cc`. Set `REPORT_RECIPIENT` yourself before you run it. `INFRAI_API_KEY` comes from the environment, and the request uses `Authorization: Bearer`.

## The workflow

`ReportJob` is the handoff point between three small pieces: a media user, a generated PDF report body, and creator delivery. `build_email` is the business rule. If the recipient is blank or the report is empty, it should not turn into a send request. The returned envelope is checked before the result is accepted, including `ok`, `data`, `error`, and `metadata`.

The client pattern is `infrai.email.send`. In this Rust version, that shows up as `api_request` and the `POST /v1/email/send` request builder. The body uses only `to`, `subject`, and `body`. The sender stays on the service default. The response payload carries `message_id` for the delivery record.

## Migration checklist

1. Run the focused test: `cargo test only_a_generated_report_with_a_recipient_becomes_an_email`.
2. Compare the printed request against the current SES and wkhtmltopdf job contract.
3. Point the worker at the service boundary and record the returned `message_id`.
4. Cut over one creator cohort first, then widen it once delivery records line up with the old job count.

## Rollback

Keep the current worker enabled behind the same job queue for the first cohort. If delivery records drift, stop taking new jobs on this worker, replay queued jobs through the old path, and keep the generated report body around for inspection.

## Layout

`src/report_delivery.rs` holds the domain types, typed errors, request boundary, and focused test. `src/main.rs` is the named runnable example. There are no SDK dependencies. It is a plain HTTP request shape you can copy into any Rust HTTP client.

## License

MIT

## Before this ships: Media Report Mailer Rust

Quick start is above. For a real deployment you will also need the setup below. These notes apply to Media Report Mailer Rust.

**Account & key**

**Media Report Mailer Rust:** Sign in once at the [Infrai console](https://infrai.cc) to get a key. Infrai gives you one key and one bill across every capability, from any language over plain HTTP. Top-ups, autorecharge, and usage are documented here: https://docs.infrai.cc.

**Media Report Mailer Rust: Email deliverability (required for real sending)**
- **Media Report Mailer Rust:** By default, mail goes out through a **shared** verified sender. Fine for testing. Less fine for real volume, since you get a generic From, limited throughput, and shared reputation.
- **Media Report Mailer Rust:** For production, verify **your own** domain: `POST /v1/email/domain/verify` with `{"domain":"mail.yourco.com"}`, add the returned **SPF / DKIM / DMARC** DNS records, then send with `from: "you@mail.yourco.com"`.
- **Media Report Mailer Rust:** Use a dedicated subdomain and warm it up over a few days to protect deliverability.
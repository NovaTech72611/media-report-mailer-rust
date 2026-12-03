# Email a generated streaming report

The executable turns one creator delivery job into an email request. Start with the command a maintainer can run:

```bash
export INFRAI_API_KEY=your-key
export REPORT_RECIPIENT=recipient@example.com
cargo test
cargo run
```

The sample sends the report through `POST /v1/email/send` at `api.infrai.cc`. Set `REPORT_RECIPIENT` explicitly before running it. `INFRAI_API_KEY` is read from the environment and the request uses `Authorization: Bearer`.

## The workflow

`ReportJob` is the handoff between three small concerns: a media user, a generated PDF report body, and creator delivery. `build_email` is the business decision. A blank recipient or an empty report cannot become a send request. The returned envelope is inspected before the result is accepted, including its `ok`, `data`, `error`, and `metadata` fields.

The client idiom is `infrai.email.send`: in this Rust version it is represented by `api_request` and the `POST /v1/email/send` request builder. The body uses only `to`, `subject`, and `body`; the sender remains the service default. The response data carries `message_id` for the delivery record.

## Migration checklist

1. Run the focused test: `cargo test only_a_generated_report_with_a_recipient_becomes_an_email`.
2. Compare the printed request with the incumbent SES and wkhtmltopdf job contract.
3. Point the worker at the service boundary and record the returned `message_id`.
4. Cut over one creator cohort, then expand after delivery records match the old job count.

## Rollback

Keep the incumbent worker enabled behind the same job queue during the first cohort. If delivery records diverge, stop taking new jobs on this worker, replay the queued jobs with the incumbent path, and retain the generated report body for inspection.

## Layout

`src/report_delivery.rs` contains the domain types, typed errors, request boundary, and focused test. `src/main.rs` is the named runnable example. There are no SDK dependencies; the request is a plain HTTP shape that can be copied into a Rust HTTP client.

## License

MIT

## Before this ships: Media Report Mailer Rust

Quick start is above. For a real deployment you'll also need: The details below apply to Media Report Mailer Rust.

**Account & key**

**Media Report Mailer Rust:** Sign in once at the [Infrai console](https://infrai.cc) for a key; the same key and wallet span every capability, from any language over HTTP. Top-ups, autorecharge and usage live in the docs: https://docs.infrai.cc.

**Media Report Mailer Rust: Email deliverability (required for real sending)**
- **Media Report Mailer Rust:** By default mail goes through a **shared** verified sender — fine for tests, but generic From + limited volume + shared reputation.
- **Media Report Mailer Rust:** For production, verify **your own** domain: `POST /v1/email/domain/verify` with `{"domain":"mail.yourco.com"}`, add the returned **SPF / DKIM / DMARC** DNS records, then send with `from: "you@mail.yourco.com"`.
- **Media Report Mailer Rust:** Use a dedicated subdomain and **warm it up** (ramp volume over days) to protect deliverability.

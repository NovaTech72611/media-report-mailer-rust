use media_report_mailer::{deliver_report, ReportJob, StreamingUser};
use std::future::Future;

fn block_on<T>(future: impl Future<Output = T>) -> T {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    let mut future = pin!(future);
    match future.as_mut().poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("report delivery did not finish"),
    }
}

fn main() {
    let recipient = std::env::var("REPORT_RECIPIENT")
        .expect("REPORT_RECIPIENT must be set to an intended recipient");
    let job = ReportJob {
        user: StreamingUser {
            email: recipient,
            display_name: "Mina".into(),
        },
        pdf_body: "PDF report: 12 hours streamed\nTop channel: documentaries".into(),
    };
    match block_on(deliver_report(job)) {
        Ok(request) => println!("sent email to {}", request.to),
        Err(error) => eprintln!("delivery rejected: {error:?}"),
    }
}

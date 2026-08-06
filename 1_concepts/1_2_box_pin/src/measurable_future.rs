use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use pin_project::pin_project;
use std::time::Instant;

#[pin_project]
pub struct MeasurableFuture<Fut>
where Fut: Future {
    #[pin]
    inner_future: Fut,
    started_at: Option<Instant>,
}

impl <Fut: Future> MeasurableFuture<Fut> {
    pub fn new(inner_future: Fut) -> Self {
        Self {
            inner_future,
            started_at: None,
        }
    }
}

impl<Fut: Future> Future for MeasurableFuture<Fut> {

    type Output = Fut::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();
        let started = this.started_at;
        match started {
            None => *started = Option::from(Instant::now()),
            _ => {}
        }
        let res = this.inner_future.poll(cx);
        match res {
            Poll::Ready(output) => {
                println!("time to complete: {} ns", started.unwrap().elapsed().as_nanos());
                Poll::Ready(output)
            },
            Poll::Pending => {
                Poll::Pending
            },
        }
    }
}

#[cfg(test)]
mod tests {
    // Wrote a basic use-case in main
    // Lets imagine I have all time in universe I would give MeasurableFuture a writer and write
    // nanoseconds to complete, also thinking about FnOnce seems the most suitable one - as it a
    // closure that is executed once MeasurableFuture is complete and pass nanoseconds inside

    // Also would write a test and bench and pass future that blocks for 100ms or something,
    // and then read the actual wait time from MeasurableFuture and check that
    // delta is < x% threshold

    // another idea - write a test suite without tokio...
}
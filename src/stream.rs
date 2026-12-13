use crate::{config::Config, generator::Generator, limits::Permit, models::Progress};
use axum::response::sse::Event;
use std::convert::Infallible;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tokio_stream::{Stream, wrappers::ReceiverStream};

pub fn make_stream(
    config: Config,
    permit: Permit,
) -> impl Stream<Item = Result<Event, Infallible>> {
    let (tx, rx) = mpsc::channel(8);
    tokio::spawn(async move {
        let mut g = Generator::random();
        let meta = g.metadata(&config);
        if send(
            &tx,
            Event::default().event("start").json_data(&meta).unwrap(),
        )
        .await
        .is_err()
        {
            tracing::info!("archive stream client disconnected before start");
            return;
        }
        let started = Instant::now();
        let mut sent = 0usize;
        let mut since_keepalive = Instant::now();
        'outer: while sent < config.max_words_per_stream
            && started.elapsed() < Duration::from_secs(config.max_stream_duration_secs)
        {
            for word in g.words() {
                if sent >= config.max_words_per_stream
                    || started.elapsed() >= Duration::from_secs(config.max_stream_duration_secs)
                {
                    break 'outer;
                }
                let event = match Event::default()
                    .event("word")
                    .json_data(serde_json::json!({"text": word}))
                {
                    Ok(event) => event,
                    Err(_) => return,
                };
                if send(&tx, event).await.is_err() {
                    tracing::info!(words_sent = sent, "archive stream client disconnected");
                    return;
                }
                sent += 1;
                if sent % 24 == 0
                    && send(&tx, Event::default().event("newline").data("{}"))
                        .await
                        .is_err()
                {
                    return;
                }
                if sent % 20 == 0 {
                    let p = Progress {
                        words_sent: sent,
                        words_total: config.max_words_per_stream,
                        percent: ((sent * 100) / config.max_words_per_stream) as u8,
                    };
                    if send(
                        &tx,
                        Event::default().event("progress").json_data(p).unwrap(),
                    )
                    .await
                    .is_err()
                    {
                        return;
                    }
                }
                if since_keepalive.elapsed() >= Duration::from_secs(10) {
                    if send(&tx, Event::default().comment("keepalive"))
                        .await
                        .is_err()
                    {
                        return;
                    }
                    since_keepalive = Instant::now();
                }
                tokio::select! { _ = tokio::time::sleep(Duration::from_millis(config.word_delay_ms)) => {}, _ = tx.closed() => { return; } }
            }
        }
        let links = g.links(config.max_links_per_stream.min(10));
        if send(
            &tx,
            Event::default().event("links").json_data(links).unwrap(),
        )
        .await
        .is_ok()
        {
            let _ = send(&tx, Event::default().event("done").data("{}")).await;
            tracing::info!(words_sent = sent, "archive stream completed");
        }
        drop(permit);
    });
    ReceiverStream::new(rx)
}
async fn send(tx: &mpsc::Sender<Result<Event, Infallible>>, event: Event) -> Result<(), ()> {
    tx.send(Ok(event)).await.map_err(|_| ())
}

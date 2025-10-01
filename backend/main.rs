use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::producer::{FutureProducer, FutureRecord};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Deserialize, Serialize)]
struct TradeData {
    token_address: String,
    price_in_sol: f64,
    block_time: String,
}

#[tokio::main]
async fn main() {
    let consumer: StreamConsumer = ClientConfig::new()
        .set("bootstrap.servers", "localhost:9092")
        .set("group.id", "rsi-group")
        .set("auto.offset.reset", "earliest")
        .create()
        .expect("Consumer creation failed");

    consumer.subscribe(&["trade-data"]).unwrap();

    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", "localhost:9092")
        .create()
        .expect("Producer creation failed");

    println!("Backend running, calculating RSI...");

    use futures::StreamExt;
    let mut stream = consumer.stream();
    let mut prices: Vec<f64> = Vec::new();

    while let Some(result) = stream.next().await {
        match result {
            Ok(m) => {
                if let Some(payload) = m.payload_view::<str>() {
                    if let Ok(trade) = serde_json::from_str::<TradeData>(payload) {
                        prices.push(trade.price_in_sol);
                        if prices.len() > 14 {
                            prices.remove(0);
                        }
                        if prices.len() == 14 {
                            let rsi = calculate_rsi(&prices);
                            let msg = serde_json::to_string(&(trade.token_address.clone(), rsi)).unwrap();
                            producer.send(FutureRecord::to("rsi-data").payload(&msg).key("key"), Duration::from_secs(0)).await.unwrap();
                            println!("RSI for {}: {}", trade.token_address, rsi);
                        }
                    }
                }
            }
            Err(e) => println!("Error: {:?}", e),
        }
    }
}

fn calculate_rsi(prices: &Vec<f64>) -> f64 {
    let mut gains = 0.0;
    let mut losses = 0.0;
    for i in 1..prices.len() {
        let diff = prices[i] - prices[i - 1];
        if diff > 0.0 { gains += diff; } else { losses -= diff; }
    }
    let rs = if losses == 0.0 { 100.0 } else { gains / losses };
    100.0 - (100.0 / (1.0 + rs))
}

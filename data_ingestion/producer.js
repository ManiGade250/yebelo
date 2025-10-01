const fs = require('fs');
const csv = require('csv-parser');
const { Kafka } = require('kafkajs');

const kafka = new Kafka({ brokers: ['localhost:9092'] });
const producer = kafka.producer();

async function run() {
  await producer.connect();
  fs.createReadStream('trades_data.csv')
    .pipe(csv())
    .on('data', async (row) => {
      await producer.send({
        topic: 'trade-data',
        messages: [{ value: JSON.stringify(row) }],
      });
      console.log('Sent:', row);
    })
    .on('end', () => {
      console.log('CSV file successfully processed');
    });
}

run().catch(console.error);

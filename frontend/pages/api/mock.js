export default function handler(req, res) {
  const data = Array.from({ length: 20 }, (_, i) => ({
    time: `T${i}`,
    price: Math.random() * 100,
    rsi: Math.random() * 100,
  }));
  res.status(200).json(data);
}

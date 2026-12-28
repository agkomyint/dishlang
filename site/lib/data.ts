/**
 * Every number here came out of a real run:
 *
 *   dish run examples/sear-steak.dish --driver sim
 *
 * Nothing is illustrative. If the model changes, these values are wrong, and
 * that is the point — the page is a rendering of the same source of truth.
 */

export const SERIES = {
  time: [30, 43, 73, 103, 133, 163, 193, 223, 253, 283, 313, 327, 340],
  pan: [161, 180, 180, 180, 180, 180, 180, 180, 180, 180, 180, 180, 143],
  surface: [11, 16, 165, 166, 166, 166, 167, 167, 167, 167, 168, 168, 143],
  core: [5.0, 5.0, 5.0, 5.6, 8.5, 13.7, 20.6, 28.1, 35.8, 43.5, 50.8, 54.2, 57.2],
  browning: [0, 0, 0.02, 0.05, 0.08, 0.11, 0.15, 0.18, 0.21, 0.25, 0.28, 0.3, 0.31],
};

export const TASTE: { name: string; value: number }[] = [
  { name: "juiciness", value: 0.83 },
  { name: "tenderness", value: 0.7 },
  { name: "aroma", value: 0.31 },
  { name: "umami", value: 0.58 },
  { name: "richness", value: 0.47 },
  { name: "saltiness", value: 0.84 },
  { name: "sourness", value: 0.0 },
  { name: "sweetness", value: 0.0 },
  { name: "bitterness", value: 0.0 },
  { name: "doneness", value: 0.35 },
];

export const DEMAND: { item: string; qty: string }[] = [
  { item: "butter", qty: "4.80 kg" },
  { item: "cheese", qty: "12.00 kg" },
  { item: "onion", qty: "30.00 kg" },
  { item: "rice", qty: "36.00 kg" },
  { item: "salt", qty: "2.28 kg" },
  { item: "stock", qty: "60.00 l" },
  { item: "tomato", qty: "156.00 kg" },
];

import { button, text } from "cart-sdk";

export function init(): void {}

export function update(): void {
  text("HELLO", 10, 10, "white");
  if (button("fire")) fetch("https://example.com");
}

"use strict";

const element = (id) => document.getElementById(id);
const depth = element("depth");

function decimal(value) {
  if (typeof value !== "string" || !/^\d+(\.\d+)?$/.test(value)) {
    throw new Error("The order-book API returned an invalid decimal.");
  }
  const [whole, fraction = ""] = value.split(".");
  return {units: BigInt(whole + fraction), scale: fraction.length};
}

function combine(left, right, subtract = false) {
  const scale = Math.max(left.scale, right.scale);
  const units = (value) => value.units * 10n ** BigInt(scale - value.scale);
  return {units: units(left) + (subtract ? -1n : 1n) * units(right), scale};
}

function format({units, scale}) {
  const negative = units < 0n;
  const digits = (negative ? -units : units).toString().padStart(scale + 1, "0");
  const fraction = scale ? digits.slice(-scale).replace(/0+$/, "") : "";
  const whole = scale ? digits.slice(0, -scale) : digits;
  return (negative ? "-" : "") + whole + (fraction ? "." + fraction : "");
}

function renderSide(id, levels) {
  const rows = document.createDocumentFragment();
  let total = {units: 0n, scale: 0};
  for (const level of levels) {
    total = combine(total, decimal(level.quantity));
    const row = document.createElement("tr");
    for (const value of [level.price, level.quantity, format(total)]) {
      const cell = document.createElement("td");
      cell.textContent = value;
      row.append(cell);
    }
    rows.append(row);
  }
  element(id).replaceChildren(rows);
}

function render(book) {
  renderSide("bids", book?.bids ?? []);
  renderSide("asks", book?.asks ?? []);
  const bid = book?.bids[0].price;
  const ask = book?.asks[0].price;
  const values = {
    symbol: book?.symbol,
    bid,
    ask,
    spread: book ? format(combine(decimal(ask), decimal(bid), true)) : undefined,
    age: book ? book.age_ms + " ms" : undefined,
  };
  for (const [id, value] of Object.entries(values)) element(id).textContent = value ?? "—";
}

async function poll() {
  if (!document.hidden) {
    const selectedDepth = depth.value;
    try {
      const response = await fetch("/api/book?depth=" + selectedDepth);
      if (!response.ok) throw new Error((await response.text()).trim());
      const book = await response.json();
      if (depth.value === selectedDepth) {
        render(book);
        status("Receiving snapshots");
      }
    } catch (error) {
      render();
      status(error.message);
    }
  }
  setTimeout(poll, 500);
}

function status(message) {
  const statusLine = element("status");
  if (statusLine.textContent !== message) statusLine.textContent = message;
}

poll();

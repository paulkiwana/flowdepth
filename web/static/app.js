const symbols = ["BTCUSDT", "ETHUSDT", "SOLUSDT"];

async function refreshMarkets() {
  try {
    const responses = await Promise.all(
      symbols.map((symbol) =>
        fetch(`https://api.binance.com/api/v3/ticker/24hr?symbol=${symbol}`)
      )
    );
    const tickers = await Promise.all(
      responses.map(async (response) => {
        if (!response.ok) throw new Error(`Binance returned ${response.status}`);
        return response.json();
      })
    );
    const bySymbol = new Map(tickers.map((ticker) => [ticker.symbol, ticker]));

    symbols.forEach((symbol) => {
      const card = document.querySelector(`[data-symbol="${symbol}"]`);
      const ticker = bySymbol.get(symbol);
      if (!card || !ticker) return;

      const price = Number(ticker.lastPrice);
      const change = Number(ticker.priceChangePercent);
      card.querySelector(".price").textContent = price.toLocaleString("en-US", {
        style: "currency",
        currency: "USD",
        maximumFractionDigits: price < 10 ? 3 : 2,
      });
      const changeElement = card.querySelector(".change");
      changeElement.textContent = `${change >= 0 ? "+" : ""}${change.toFixed(2)}% 24h`;
      changeElement.className = `change ${change >= 0 ? "up" : "down"}`;
    });

    document.querySelector("#updated").textContent =
      `Updated ${new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}`;
  } catch (error) {
    document.querySelector("#updated").textContent = "Live data temporarily unavailable";
  }
}

refreshMarkets();
setInterval(refreshMarkets, 30_000);

import { useState } from "react";
import { getScore } from "./credchain";

export default function App() {
  const [wallet, setWallet] = useState("");
  const [score, setScore] = useState<bigint | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  async function handleLookup() {
    if (!wallet.trim()) return;
    setLoading(true);
    setError("");
    setScore(null);
    try {
      const s = await getScore(wallet.trim());
      setScore(s);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : "Something went wrong");
    } finally {
      setLoading(false);
    }
  }

  return (
    <main style={{ maxWidth: 480, margin: "80px auto", fontFamily: "sans-serif", padding: "0 16px" }}>
      <h1>CredChain</h1>
      <p style={{ color: "#666" }}>Portable on-chain reputation for Stellar wallets.</p>

      <div style={{ marginTop: 32 }}>
        <label htmlFor="wallet-input">Wallet Address</label>
        <br />
        <input
          id="wallet-input"
          type="text"
          placeholder="G..."
          value={wallet}
          onChange={(e) => setWallet(e.target.value)}
          style={{ width: "100%", padding: "8px", marginTop: 8, boxSizing: "border-box" }}
        />
        <button
          onClick={handleLookup}
          disabled={loading}
          style={{ marginTop: 12, padding: "8px 20px", cursor: "pointer" }}
        >
          {loading ? "Loading..." : "Check Score"}
        </button>
      </div>

      {score !== null && (
        <div style={{ marginTop: 32, padding: 20, background: "#f0f4ff", borderRadius: 8 }}>
          <p style={{ margin: 0, fontSize: 14, color: "#555" }}>Reputation Score</p>
          <p style={{ margin: "8px 0 0", fontSize: 48, fontWeight: "bold" }}>{score.toString()}</p>
        </div>
      )}

      {error && (
        <p style={{ color: "red", marginTop: 16 }}>{error}</p>
      )}
    </main>
  );
}

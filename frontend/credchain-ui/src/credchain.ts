import * as StellarSdk from "@stellar/stellar-sdk";

// Replace with your deployed contract ID after running: soroban contract deploy
export const CONTRACT_ID = import.meta.env.VITE_CONTRACT_ID ?? "";
export const RPC_URL =
  import.meta.env.VITE_RPC_URL ?? "https://soroban-testnet.stellar.org";
export const NETWORK_PASSPHRASE =
  import.meta.env.VITE_NETWORK_PASSPHRASE ??
  StellarSdk.Networks.TESTNET;

const server = new StellarSdk.SorobanRpc.Server(RPC_URL);

/**
 * Read-only call — fetches reputation score for a wallet address.
 * Uses simulateTransaction so no signing needed.
 */
export async function getScore(walletAddress: string): Promise<bigint> {
  const contract = new StellarSdk.Contract(CONTRACT_ID);
  const account = await server.getAccount(walletAddress);

  const tx = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(
      contract.call(
        "get_score",
        StellarSdk.nativeToScVal(walletAddress, { type: "address" })
      )
    )
    .setTimeout(30)
    .build();

  const sim = await server.simulateTransaction(tx);
  if (StellarSdk.SorobanRpc.Api.isSimulationError(sim)) {
    throw new Error(sim.error);
  }

  const result = sim.result?.retval;
  return result ? StellarSdk.scValToNative(result) : 0n;
}

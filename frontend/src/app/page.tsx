import Link from "next/link";

export default function HomePage() {
  return (
    <main className="flex flex-col items-center justify-center min-h-screen px-6 text-center">
      <h1 className="text-5xl font-bold mb-4 text-brand">Soroban Film Funding DAO</h1>
      <p className="text-gray-400 text-lg max-w-xl mb-10">
        Decentralized film financing powered by the Stellar/Soroban ecosystem.
        Fund projects, vote on proposals, and share in the revenue.
      </p>
      <div className="flex gap-4">
        <Link
          href="/marketplace"
          className="bg-brand hover:bg-brand-dark px-6 py-3 rounded-lg font-semibold transition"
        >
          Browse Projects
        </Link>
        <Link
          href="/submit"
          className="border border-brand text-brand hover:bg-brand hover:text-white px-6 py-3 rounded-lg font-semibold transition"
        >
          Submit a Project
        </Link>
      </div>
    </main>
  );
}

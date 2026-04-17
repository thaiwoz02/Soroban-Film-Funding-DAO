"use client";

import { useEffect, useState } from "react";

interface Proposal {
  id: number;
  title: string;
  description: string;
  proposer: string;
  votes_for: number;
  votes_against: number;
  status: string;
}

export default function GovernancePage() {
  const [proposals, setProposals] = useState<Proposal[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    fetch("/api/proposals")
      .then((r) => r.json())
      .then(setProposals)
      .finally(() => setLoading(false));
  }, []);

  const vote = async (id: number, support: boolean) => {
    await fetch(`/api/proposals/${id}/vote`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ support }),
    });
    // Refresh
    const updated = await fetch("/api/proposals").then((r) => r.json());
    setProposals(updated);
  };

  return (
    <main className="max-w-4xl mx-auto px-6 py-12">
      <h1 className="text-3xl font-bold mb-8">Governance Proposals</h1>
      {loading ? (
        <p className="text-gray-400">Loading proposals...</p>
      ) : proposals.length === 0 ? (
        <p className="text-gray-400">No active proposals.</p>
      ) : (
        <ul className="flex flex-col gap-6">
          {proposals.map((p) => (
            <li key={p.id} className="bg-gray-800 rounded-xl p-6">
              <h2 className="text-xl font-semibold mb-1">{p.title}</h2>
              <p className="text-gray-400 text-sm mb-3">{p.description}</p>
              <div className="flex gap-4 text-sm mb-4">
                <span className="text-green-400">For: {p.votes_for}</span>
                <span className="text-red-400">Against: {p.votes_against}</span>
                <span className="text-gray-400">Status: {p.status}</span>
              </div>
              {p.status === "Active" && (
                <div className="flex gap-3">
                  <button
                    onClick={() => vote(p.id, true)}
                    className="bg-green-600 hover:bg-green-700 px-4 py-2 rounded-lg text-sm font-medium transition"
                  >
                    Vote For
                  </button>
                  <button
                    onClick={() => vote(p.id, false)}
                    className="bg-red-600 hover:bg-red-700 px-4 py-2 rounded-lg text-sm font-medium transition"
                  >
                    Vote Against
                  </button>
                </div>
              )}
            </li>
          ))}
        </ul>
      )}
    </main>
  );
}

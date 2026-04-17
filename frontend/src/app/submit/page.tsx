"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";

export default function SubmitProjectPage() {
  const router = useRouter();
  const [form, setForm] = useState({
    title: "",
    description: "",
    goal: "",
    deadline: "",
  });
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState("");

  const handleChange = (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => {
    setForm({ ...form, [e.target.name]: e.target.value });
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setSubmitting(true);
    setError("");
    try {
      const res = await fetch("/api/projects", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(form),
      });
      if (!res.ok) throw new Error("Submission failed");
      router.push("/marketplace");
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : "Unknown error");
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <main className="max-w-xl mx-auto px-6 py-12">
      <h1 className="text-3xl font-bold mb-8">Submit a Film Project</h1>
      <form onSubmit={handleSubmit} className="flex flex-col gap-4">
        <input
          name="title"
          placeholder="Project Title"
          value={form.title}
          onChange={handleChange}
          required
          className="bg-gray-800 rounded-lg px-4 py-3 outline-none focus:ring-2 focus:ring-brand"
        />
        <textarea
          name="description"
          placeholder="Project Description"
          value={form.description}
          onChange={handleChange}
          required
          rows={4}
          className="bg-gray-800 rounded-lg px-4 py-3 outline-none focus:ring-2 focus:ring-brand"
        />
        <input
          name="goal"
          type="number"
          placeholder="Funding Goal (XLM)"
          value={form.goal}
          onChange={handleChange}
          required
          className="bg-gray-800 rounded-lg px-4 py-3 outline-none focus:ring-2 focus:ring-brand"
        />
        <input
          name="deadline"
          type="date"
          value={form.deadline}
          onChange={handleChange}
          required
          className="bg-gray-800 rounded-lg px-4 py-3 outline-none focus:ring-2 focus:ring-brand"
        />
        {error && <p className="text-red-400 text-sm">{error}</p>}
        <button
          type="submit"
          disabled={submitting}
          className="bg-brand hover:bg-brand-dark py-3 rounded-lg font-semibold transition disabled:opacity-50"
        >
          {submitting ? "Submitting..." : "Submit Project"}
        </button>
      </form>
    </main>
  );
}

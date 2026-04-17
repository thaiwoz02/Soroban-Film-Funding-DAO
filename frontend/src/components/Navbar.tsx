import Link from "next/link";

export default function Navbar() {
  return (
    <nav className="border-b border-gray-800 px-6 py-4 flex items-center justify-between">
      <Link href="/" className="text-xl font-bold text-brand">
        FilmDAO
      </Link>
      <div className="flex gap-6 text-sm text-gray-300">
        <Link href="/marketplace" className="hover:text-white transition">Marketplace</Link>
        <Link href="/governance" className="hover:text-white transition">Governance</Link>
        <Link href="/submit" className="hover:text-white transition">Submit</Link>
        <Link href="/dashboard" className="hover:text-white transition">Dashboard</Link>
      </div>
    </nav>
  );
}

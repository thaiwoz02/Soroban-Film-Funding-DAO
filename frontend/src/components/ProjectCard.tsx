import Link from "next/link";

interface Project {
  id: number;
  title: string;
  description: string;
  goal: number;
  raised: number;
  creator: string;
  deadline: string;
}

export default function ProjectCard({ project }: { project: Project }) {
  const progress = Math.min((project.raised / project.goal) * 100, 100);

  return (
    <div className="bg-gray-800 rounded-xl p-6 flex flex-col gap-3 hover:ring-2 hover:ring-brand transition">
      <h2 className="text-xl font-semibold">{project.title}</h2>
      <p className="text-gray-400 text-sm line-clamp-3">{project.description}</p>

      {/* Progress bar */}
      <div className="w-full bg-gray-700 rounded-full h-2">
        <div
          className="bg-brand h-2 rounded-full transition-all"
          style={{ width: `${progress}%` }}
        />
      </div>

      <div className="flex justify-between text-sm text-gray-400">
        <span>{project.raised.toLocaleString()} / {project.goal.toLocaleString()} XLM</span>
        <span>{Math.round(progress)}%</span>
      </div>

      <p className="text-xs text-gray-500">Deadline: {project.deadline}</p>

      <Link
        href={`/marketplace/${project.id}`}
        className="mt-auto bg-brand hover:bg-brand-dark text-center py-2 rounded-lg text-sm font-medium transition"
      >
        View & Fund
      </Link>
    </div>
  );
}

import { Router, Request, Response } from "express";

const router = Router();

// In-memory store (replace with DB in production)
interface Project {
  id: number;
  title: string;
  description: string;
  goal: number;
  raised: number;
  creator: string;
  deadline: string;
  milestones: { description: string; amount: number; released: boolean }[];
}

const projects: Project[] = [];
let nextId = 1;

// GET /api/projects
router.get("/", (_req: Request, res: Response) => {
  res.json(projects);
});

// GET /api/projects/:id
router.get("/:id", (req: Request, res: Response) => {
  const project = projects.find((p) => p.id === Number(req.params.id));
  if (!project) return res.status(404).json({ error: "Not found" });
  res.json(project);
});

// POST /api/projects
router.post("/", (req: Request, res: Response) => {
  const { title, description, goal, deadline, creator = "anonymous" } = req.body;
  if (!title || !description || !goal || !deadline) {
    return res.status(400).json({ error: "Missing required fields" });
  }
  const project: Project = {
    id: nextId++,
    title,
    description,
    goal: Number(goal),
    raised: 0,
    creator,
    deadline,
    milestones: [],
  };
  projects.push(project);
  res.status(201).json(project);
});

// POST /api/projects/:id/contribute
router.post("/:id/contribute", (req: Request, res: Response) => {
  const project = projects.find((p) => p.id === Number(req.params.id));
  if (!project) return res.status(404).json({ error: "Not found" });
  const { amount } = req.body;
  if (!amount || Number(amount) <= 0) return res.status(400).json({ error: "Invalid amount" });
  project.raised += Number(amount);
  res.json(project);
});

export default router;

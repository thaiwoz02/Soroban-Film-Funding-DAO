import { Router, Request, Response } from "express";

const router = Router();

interface Proposal {
  id: number;
  title: string;
  description: string;
  proposer: string;
  votes_for: number;
  votes_against: number;
  status: "Active" | "Passed" | "Rejected";
}

const proposals: Proposal[] = [];
let nextId = 1;

// GET /api/proposals
router.get("/", (_req: Request, res: Response) => {
  res.json(proposals);
});

// GET /api/proposals/:id
router.get("/:id", (req: Request, res: Response) => {
  const proposal = proposals.find((p) => p.id === Number(req.params.id));
  if (!proposal) return res.status(404).json({ error: "Not found" });
  res.json(proposal);
});

// POST /api/proposals
router.post("/", (req: Request, res: Response) => {
  const { title, description, proposer = "anonymous" } = req.body;
  if (!title || !description) return res.status(400).json({ error: "Missing fields" });
  const proposal: Proposal = {
    id: nextId++,
    title,
    description,
    proposer,
    votes_for: 0,
    votes_against: 0,
    status: "Active",
  };
  proposals.push(proposal);
  res.status(201).json(proposal);
});

// POST /api/proposals/:id/vote
router.post("/:id/vote", (req: Request, res: Response) => {
  const proposal = proposals.find((p) => p.id === Number(req.params.id));
  if (!proposal) return res.status(404).json({ error: "Not found" });
  if (proposal.status !== "Active") return res.status(400).json({ error: "Voting closed" });

  const { support } = req.body;
  if (support) {
    proposal.votes_for += 1;
  } else {
    proposal.votes_against += 1;
  }
  res.json(proposal);
});

// POST /api/proposals/:id/finalize
router.post("/:id/finalize", (req: Request, res: Response) => {
  const proposal = proposals.find((p) => p.id === Number(req.params.id));
  if (!proposal) return res.status(404).json({ error: "Not found" });
  if (proposal.status !== "Active") return res.status(400).json({ error: "Already finalized" });

  proposal.status = proposal.votes_for > proposal.votes_against ? "Passed" : "Rejected";
  res.json(proposal);
});

export default router;

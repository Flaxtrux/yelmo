import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { translate } from './i18n';
import type { Config } from './config';

export interface AgentInfo {
  id: string;
  enabled: boolean;
}

export interface AgentSession {
  agent: string;
  session_id: string;
  cwd: string;
  state: string;
}

export const agentState = $state<{
  agents: AgentInfo[];
  sessions: AgentSession[];
}>({ agents: [], sessions: [] });

const AGENT_KEYS: Record<string, string> = {
  opencode: 'agents.opencode',
  'claude-code': 'agents.claudeCode',
  codex: 'agents.codex',
};

export function agentLabel(id: string, language: 'en' | 'es'): string {
  return translate(language, AGENT_KEYS[id] ?? id);
}

export async function loadAgents(): Promise<void> {
  const [agents, sessions] = await Promise.all([
    invoke<AgentInfo[]>('list_agents'),
    invoke<AgentSession[]>('agent_states'),
  ]);
  agentState.agents = agents;
  agentState.sessions = sessions;
}

export async function setAgentEnabled(id: string, enabled: boolean): Promise<Config> {
  return invoke<Config>('set_agent_enabled', { agent: id, enabled });
}

export async function setAgentsEnabled(enabled: boolean): Promise<Config> {
  return invoke<Config>('set_agents_enabled', { enabled });
}

export async function subscribeAgents(): Promise<UnlistenFn> {
  return await listen<{ sessions: AgentSession[] }>('agents-updated', (event) => {
    agentState.sessions = event.payload.sessions;
  });
}

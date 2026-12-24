import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/react';
import { invoke } from '@tauri-apps/api/core';
import App from '../App';
import { useStore } from '../stores/useStore';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/plugin-shell', () => ({ open: vi.fn() }));

const mockInvoke = vi.mocked(invoke);

function mockBackend(responses: Record<string, unknown>) {
  mockInvoke.mockImplementation(async (command) => {
    if (!(command in responses)) throw new Error(`Unexpected command: ${command}`);
    return responses[command];
  });
}

const configured = { is_configured: true, get_llm_provider: 'none', get_leads: [] };

describe('App', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    useStore.setState({ leads: [], config: null, isLoading: false, error: null });
  });

  it('shows the setup wizard on first run', async () => {
    mockBackend({ is_configured: false });
    render(<App />);
    expect(await screen.findByText('Welcome to Cozy CRM')).toBeInTheDocument();
  });

  it('walks through both setup steps', async () => {
    mockBackend({ is_configured: false, set_api_key: null, get_leads: [] });
    render(<App />);
    fireEvent.change(await screen.findByPlaceholderText('sk-ant-api03-...'), {
      target: { value: 'test-key' },
    });
    fireEvent.click(screen.getByText('Connect & Continue'));
    fireEvent.click(await screen.findByText('Go to Dashboard'));
    expect(await screen.findByText('Add Lead')).toBeInTheDocument();
  });

  it('shows the leads view once configured', async () => {
    mockBackend(configured);
    render(<App />);
    expect(await screen.findByText('Add Lead')).toBeInTheDocument();
    expect(screen.getByText('Cozy')).toBeInTheDocument();
  });

  it('shows metrics from the backend', async () => {
    mockBackend({
      ...configured,
      get_metrics: {
        totalLeads: 4,
        conversionRate: 25,
        neverContactedCount: 1,
        contactsThisWeek: 1,
        contactsThisMonth: 2,
        statusBreakdown: [],
        monthlyNewLeads: [],
      },
    });
    render(<App />);
    fireEvent.click(await screen.findByText('Metrics'));
    expect(await screen.findByText('25%')).toBeInTheDocument();
  });

  it('does not overwrite the saved key with a blank one', async () => {
    mockBackend({ ...configured, get_llm_provider: 'openai' });
    render(<App />);
    fireEvent.click(await screen.findByText('Settings'));
    fireEvent.click(screen.getByText('Change Provider'));
    fireEvent.click(screen.getByText('Save Settings'));
    expect(await screen.findByText('Please enter an API key.')).toBeInTheDocument();
    expect(mockInvoke).not.toHaveBeenCalledWith('set_api_key', expect.anything());
  });
});

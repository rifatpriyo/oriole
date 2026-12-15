import { existsSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { baseService, serviceIcon, type ServiceId } from './shell';

describe('baseService', () => {
  it('leaves a service as it is and takes the slot off an extra account', () => {
    const cases: [ServiceId, string][] = [
      ['gmail', 'gmail'],
      ['gmail-2', 'gmail'],
      ['whatsapp-3', 'whatsapp'],
      ['outlook-4', 'outlook'],
      ['classroom-2', 'classroom'],
      ['slack-2', 'slack'],
      ['telegram', 'telegram'],
    ];
    for (const [id, base] of cases) expect(baseService(id)).toBe(base);
  });

  it('gives every account its service\'s icon', () => {
    expect(serviceIcon('gmail-2')).toBe(serviceIcon('gmail'));
    for (const id of ['discord-2', 'whatsapp-2', 'outlook-2', 'gmail-2', 'classroom-2', 'slack-2'] as const) {
      expect(existsSync(`public${serviceIcon(id)}`)).toBe(true);
    }
  });
});

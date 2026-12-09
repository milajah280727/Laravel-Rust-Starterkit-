import type { FormRoute } from '@/routes';

export const send = Object.assign(() => '/verify-email', {
    form: (): FormRoute => ({ action: '/verify-email', method: 'post' }),
});

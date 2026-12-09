import type { FormRoute } from '@/routes';

export const store = {
    form: (): FormRoute => ({ action: '/login', method: 'post' }),
};

import type { FormRoute } from '@/routes';

export const store = {
    form: (): FormRoute => ({ action: '/register', method: 'post' }),
};

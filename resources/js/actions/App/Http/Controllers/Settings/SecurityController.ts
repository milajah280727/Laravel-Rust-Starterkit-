import type { FormRoute } from '@/routes';

const update = {
    form: (): FormRoute => ({ action: '/settings/password', method: 'put' }),
};

export default { update };

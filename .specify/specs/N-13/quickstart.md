# Quickstart N-13

```sh
cd app/fe
npm run test:unit   # api-error.spec.ts, form-errors.spec.ts
npm run build && npm run lint
```

Dùng trong form:

```ts
const form = useFormErrors()
try { await api('/x', { method: 'POST', body }) } catch (e) { form.setFromError(e) }
```

```vue
<input @input="form.clearField('email')" />
<FieldError :errors="form.all('email')" />
```

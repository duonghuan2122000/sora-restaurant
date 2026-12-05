import { api, web, type FieldErrors } from '@/lib/api'

/** Thông tin thương hiệu (B-01); chuỗi rỗng nghĩa là chưa có. */
export interface Brand {
  name: string
  logo_url: string
  cover_url: string
  brand_color: string
}

interface BrandResponse {
  name: string | null
  logo_url: string | null
  cover_url: string | null
  brand_color: string | null
}

const COLOR_PATTERN = /^#[0-9a-fA-F]{6}$/

function fromResponse(r: BrandResponse): Brand {
  return {
    name: r.name ?? '',
    logo_url: r.logo_url ?? '',
    cover_url: r.cover_url ?? '',
    brand_color: r.brand_color ?? '',
  }
}

export async function fetchBrand(): Promise<Brand> {
  return fromResponse(await api<BrandResponse>('/brand'))
}

export async function saveBrand(brand: Brand): Promise<Brand> {
  const saved = await web<BrandResponse>('/brand', {
    method: 'PUT',
    body: JSON.stringify({ ...brand, name: brand.name.trim() }),
  })
  return fromResponse(saved)
}

/** Kiểm tra phía client, cùng luật với máy chủ; trả lỗi theo trường (rỗng = hợp lệ). */
export function validateBrand(brand: Brand): FieldErrors {
  const errors: FieldErrors = {}
  const name = brand.name.trim()
  if (name === '') errors.name = ['Vui lòng nhập tên thương hiệu.']
  else if (name.length > 100) errors.name = ['Tên thương hiệu tối đa 100 ký tự.']
  if (brand.brand_color !== '' && !COLOR_PATTERN.test(brand.brand_color)) {
    errors.brand_color = ['Màu phải có dạng #RRGGBB, ví dụ #D4380D.']
  }
  if (brand.logo_url.length > 500) errors.logo_url = ['Đường dẫn logo tối đa 500 ký tự.']
  if (brand.cover_url.length > 500) errors.cover_url = ['Đường dẫn ảnh bìa tối đa 500 ký tự.']
  return errors
}

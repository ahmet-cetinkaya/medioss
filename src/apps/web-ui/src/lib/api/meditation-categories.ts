import type { Category, CountedCategory } from "./meditation-types";
import { fetchAll, type Page } from "./page";
import { request } from "./request";

const CATEGORIES = "/api/meditation/categories";

/** A batch of categories also counts the programs without one. */
type CategoryPage = Page<CountedCategory> & { uncategorized_count: number };

/** Every category, and how many programs have none. */
export type CategoryChoices = {
  categories: CountedCategory[];
  uncategorizedCount: number;
};

export async function fetchCategories(): Promise<Category[]> {
  return fetchAll<Category>(CATEGORIES, "categories.load");
}

export async function fetchCategoryChoices(): Promise<CategoryChoices> {
  let uncategorizedCount = 0;
  const categories = await fetchAll<CountedCategory>(
    CATEGORIES,
    "categories.load",
    (page) => {
      uncategorizedCount = (page as CategoryPage).uncategorized_count;
    },
  );
  return { categories, uncategorizedCount };
}

export async function renameCategory(id: number, name: string): Promise<void> {
  await request(
    `/api/meditation/categories/${id}`,
    { method: "PUT", body: JSON.stringify({ name }) },
    { action: "category.rename" },
  );
}

export async function deleteCategory(id: number): Promise<void> {
  await request(
    `/api/meditation/categories/${id}`,
    { method: "DELETE" },
    { action: "category.delete" },
  );
}

export async function createCategory(name: string): Promise<Category> {
  return request(
    "/api/meditation/categories",
    { method: "POST", body: JSON.stringify({ name }) },
    { action: "category.create" },
  );
}

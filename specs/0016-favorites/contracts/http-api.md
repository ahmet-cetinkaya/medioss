# HTTP API Contract: Favorites

## Endpoints

### 1. List Favorite Programs

- **Method / Path**: `GET /api/meditation/programs/favorites`
- **Authentication**: Required (cookie-based session)
- **Response**: `200 OK` with JSON array of `ProgramResponse` objects (with `favorite: true`, in name order).
- **Error Responses**: `401 Unauthorized` if not signed in.

### 2. Favorite a Program

- **Method / Path**: `PUT /api/meditation/programs/{id}/favorite`
- **Authentication**: Required (cookie-based session)
- **Security**: Origin header validation (`ensure_browser_origin`)
- **Response**: `204 No Content` (idempotent).
- **Error Responses**: `401 Unauthorized`, `403 Forbidden` (invalid origin), `404 Not Found` (unknown program ID).

### 3. Unfavorite a Program

- **Method / Path**: `DELETE /api/meditation/programs/{id}/favorite`
- **Authentication**: Required (cookie-based session)
- **Security**: Origin header validation (`ensure_browser_origin`)
- **Response**: `204 No Content` (idempotent).
- **Error Responses**: `401 Unauthorized`, `403 Forbidden` (invalid origin), `404 Not Found` (unknown program ID).

### 4. Favorite and unfavorite an Article

- **Method / Path**: `PUT /api/articles/articles/{id}/favorite` and `DELETE /api/articles/articles/{id}/favorite`
- **Authentication**: Required (cookie-based session); any signed-in user, not only admins.
- **Security**: Origin header validation (`ensure_browser_origin`)
- **Response**: `204 No Content` (idempotent; `DELETE` of a non-favorite is also `204`).
- **Error Responses**: `401 Unauthorized`, `403 Forbidden` (invalid origin), `404 Not Found` (unknown article ID).

### 5. List only favorite Articles

- **Method / Path**: `GET /api/articles/articles?favorite=true` (also with `category_id` and `search`)
- **Authentication**: Required (cookie-based session)
- **Response**: `200 OK` with the usual article list items, only the caller's favorites, same order as the unfiltered list (newest first).
- **Shape change**: every article list item and the article detail carry `favorite: boolean` (additive).

## Out of Scope

- Portability export/import does not carry favorites.

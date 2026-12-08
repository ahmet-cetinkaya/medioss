# HTTP API Contract: Program Favorites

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

## Out of Scope

- Article favorites arrive in a follow-up change.
- Portability export/import does not carry favorites.

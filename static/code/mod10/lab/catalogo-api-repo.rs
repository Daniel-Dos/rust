use catalogo_core::{Item, NovoItem};
use sqlx::{FromRow, SqlitePool};

/// Linha crua do banco, convertida para o tipo de domínio.
#[derive(Debug, FromRow)]
struct ItemRow {
    id: i64,
    nome: String,
    preco_centavos: i64,
}

impl From<ItemRow> for Item {
    fn from(row: ItemRow) -> Self {
        Self {
            id: row.id,
            nome: row.nome,
            preco_centavos: row.preco_centavos,
        }
    }
}

/// Repositório de itens sobre SQLite.
#[derive(Clone)]
pub struct Repo {
    pool: SqlitePool,
}

impl Repo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn listar(&self) -> Result<Vec<Item>, sqlx::Error> {
        let rows =
            sqlx::query_as::<_, ItemRow>("SELECT id, nome, preco_centavos FROM itens ORDER BY id")
                .fetch_all(&self.pool)
                .await?;

        Ok(rows.into_iter().map(Item::from).collect())
    }

    pub async fn buscar(&self, id: i64) -> Result<Option<Item>, sqlx::Error> {
        let row =
            sqlx::query_as::<_, ItemRow>("SELECT id, nome, preco_centavos FROM itens WHERE id = ?")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;

        Ok(row.map(Item::from))
    }

    pub async fn criar(&self, novo: &NovoItem) -> Result<Item, sqlx::Error> {
        let row = sqlx::query_as::<_, ItemRow>(
            "INSERT INTO itens (nome, preco_centavos) VALUES (?, ?) \
             RETURNING id, nome, preco_centavos",
        )
        .bind(novo.nome_normalizado())
        .bind(novo.preco_centavos)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn atualizar(&self, id: i64, novo: &NovoItem) -> Result<Option<Item>, sqlx::Error> {
        let row = sqlx::query_as::<_, ItemRow>(
            "UPDATE itens SET nome = ?, preco_centavos = ? WHERE id = ? \
             RETURNING id, nome, preco_centavos",
        )
        .bind(novo.nome_normalizado())
        .bind(novo.preco_centavos)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Item::from))
    }

    pub async fn remover(&self, id: i64) -> Result<bool, sqlx::Error> {
        let resultado = sqlx::query("DELETE FROM itens WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(resultado.rows_affected() == 1)
    }
}

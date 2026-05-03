const express = require('express');
const cors = require('cors');
const db = require('./db');

const TAG_MAX_LENGTH = 255;

const app = express();
const PORT = process.env.PORT || 3000;

app.use(cors());
app.use(express.json());

function validateTags(tags) {
  if (!tags || !Array.isArray(tags)) {
    return { valid: true };
  }
  
  for (const tag of tags) {
    if (typeof tag !== 'string') {
      return { valid: false, error: 'Tag must be a string' };
    }
    const trimmed = tag.trim();
    if (trimmed.length === 0) {
      return { valid: false, error: 'Tag cannot be empty or whitespace only' };
    }
    if (trimmed.length > TAG_MAX_LENGTH) {
      return { valid: false, error: `Tag exceeds maximum length of ${TAG_MAX_LENGTH} characters` };
    }
  }
  
  return { valid: true };
}

app.get('/api/snippets', (req, res) => {
  const { tag, search } = req.query;
  let query = 'SELECT s.*, GROUP_CONCAT(t.name) as tags FROM snippets s LEFT JOIN snippet_tags st ON s.id = st.snippet_id LEFT JOIN tags t ON st.tag_id = t.id';
  const params = [];
  
  const conditions = [];
  if (tag) {
    conditions.push('t.name = ?');
    params.push(tag);
  }
  if (search) {
    conditions.push('(s.title LIKE ? OR s.content LIKE ?)');
    params.push(`%${search}%`, `%${search}%`);
  }
  
  if (conditions.length > 0) {
    query += ' WHERE ' + conditions.join(' AND ');
  }
  
  query += ' GROUP BY s.id ORDER BY s.created_at DESC';
  
  db.all(query, params, (err, rows) => {
    if (err) {
      return res.status(500).json({ error: err.message });
    }
    const snippets = rows.map(row => ({
      ...row,
      tags: row.tags ? row.tags.split(',') : []
    }));
    res.json(snippets);
  });
});

app.get('/api/snippets/:id', (req, res) => {
  const { id } = req.params;
  db.get('SELECT s.*, GROUP_CONCAT(t.name) as tags FROM snippets s LEFT JOIN snippet_tags st ON s.id = st.snippet_id LEFT JOIN tags t ON st.tag_id = t.id WHERE s.id = ? GROUP BY s.id', [id], (err, row) => {
    if (err) {
      return res.status(500).json({ error: err.message });
    }
    if (!row) {
      return res.status(404).json({ error: 'Snippet not found' });
    }
    res.json({
      ...row,
      tags: row.tags ? row.tags.split(',') : []
    });
  });
});

app.post('/api/snippets', (req, res) => {
  const { title, content, tags } = req.body;
  
  const trimmedTitle = title ? title.trim() : '';
  const trimmedContent = content ? content.trim() : '';
  
  if (!trimmedTitle) {
    return res.status(400).json({ error: 'Title cannot be empty or whitespace only' });
  }
  
  if (!trimmedContent) {
    return res.status(400).json({ error: 'Content cannot be empty or whitespace only' });
  }
  
  const tagValidation = validateTags(tags);
  if (!tagValidation.valid) {
    return res.status(400).json({ error: tagValidation.error });
  }
  
  db.run('INSERT INTO snippets (title, content) VALUES (?, ?)', [trimmedTitle, trimmedContent], function(err) {
    if (err) {
      return res.status(500).json({ error: err.message });
    }
    
    const snippetId = this.lastID;
    
    if (tags && tags.length > 0) {
      tags.forEach(tagName => {
        db.get('SELECT id FROM tags WHERE name = ?', [tagName], (err, tagRow) => {
          if (err) return;
          if (tagRow) {
            db.run('INSERT INTO snippet_tags (snippet_id, tag_id) VALUES (?, ?)', [snippetId, tagRow.id]);
          } else {
            db.run('INSERT INTO tags (name) VALUES (?)', [tagName], function(err) {
              if (err) return;
              db.run('INSERT INTO snippet_tags (snippet_id, tag_id) VALUES (?, ?)', [snippetId, this.lastID]);
            });
          }
        });
      });
    }
    
    res.status(201).json({ id: snippetId, title, content, tags: tags || [] });
  });
});

app.put('/api/snippets/:id', (req, res) => {
  const { id } = req.params;
  const { title, content, tags } = req.body;
  
  const trimmedTitle = title ? title.trim() : '';
  const trimmedContent = content ? content.trim() : '';
  
  if (!trimmedTitle) {
    return res.status(400).json({ error: 'Title cannot be empty or whitespace only' });
  }
  
  if (!trimmedContent) {
    return res.status(400).json({ error: 'Content cannot be empty or whitespace only' });
  }
  
  const tagValidation = validateTags(tags);
  if (!tagValidation.valid) {
    return res.status(400).json({ error: tagValidation.error });
  }
  
  db.run('UPDATE snippets SET title = ?, content = ? WHERE id = ?', [trimmedTitle, trimmedContent, id], function(err) {
    if (err) {
      return res.status(500).json({ error: err.message });
    }
    if (this.changes === 0) {
      return res.status(404).json({ error: 'Snippet not found' });
    }
    
    db.run('DELETE FROM snippet_tags WHERE snippet_id = ?', [id], (err) => {
      if (err) return;
      
      if (tags && tags.length > 0) {
        tags.forEach(tagName => {
          db.get('SELECT id FROM tags WHERE name = ?', [tagName], (err, tagRow) => {
            if (err) return;
            if (tagRow) {
              db.run('INSERT INTO snippet_tags (snippet_id, tag_id) VALUES (?, ?)', [id, tagRow.id]);
            } else {
              db.run('INSERT INTO tags (name) VALUES (?)', [tagName], function(err) {
                if (err) return;
                db.run('INSERT INTO snippet_tags (snippet_id, tag_id) VALUES (?, ?)', [id, this.lastID]);
              });
            }
          });
        });
      }
    });
    
    res.json({ id: parseInt(id), title, content, tags: tags || [] });
  });
});

app.delete('/api/snippets/:id', (req, res) => {
  const { id } = req.params;
  
  db.run('DELETE FROM snippet_tags WHERE snippet_id = ?', [id], (err) => {
    if (err) {
      return res.status(500).json({ error: err.message });
    }
    
    db.run('DELETE FROM snippets WHERE id = ?', [id], function(err) {
      if (err) {
        return res.status(500).json({ error: err.message });
      }
      if (this.changes === 0) {
        return res.status(404).json({ error: 'Snippet not found' });
      }
      res.json({ message: 'Snippet deleted' });
    });
  });
});

app.get('/api/tags', (req, res) => {
  db.all('SELECT name FROM tags ORDER BY name', (err, rows) => {
    if (err) {
      return res.status(500).json({ error: err.message });
    }
    res.json(rows.map(row => row.name));
  });
});

app.delete('/api/snippets/cleanup/empty', (req, res) => {
  db.run('DELETE FROM snippet_tags WHERE snippet_id IN (SELECT id FROM snippets WHERE TRIM(content) = "")', (err) => {
    if (err) {
      return res.status(500).json({ error: err.message });
    }
    
    db.run('DELETE FROM snippets WHERE TRIM(content) = ""', function(err) {
      if (err) {
        return res.status(500).json({ error: err.message });
      }
      res.json({ message: `Deleted ${this.changes} empty content snippet(s)` });
    });
  });
});

app.listen(PORT, () => {
  console.log(`Server running on port ${PORT}`);
});
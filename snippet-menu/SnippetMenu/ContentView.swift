import SwiftUI

struct Snippet: Identifiable, Codable {
    let id: Int
    let title: String
    let content: String
    let tags: [String]
    let created_at: String
}

let TAG_MAX_LENGTH = 255

func validateTag(_ tag: String) -> Bool {
    let trimmed = tag.trimmingCharacters(in: .whitespacesAndNewlines)
    return !trimmed.isEmpty && trimmed.count <= TAG_MAX_LENGTH
}

struct ContentView: View {
    @State private var searchText = ""
    @State private var snippets: [Snippet] = []
    @State private var isLoading = false
    @State private var selectedSnippet: Snippet?
    @State private var copiedMessage = false
    
    let serverURL = "http://localhost:3000"
    let cachePath = FileManager.default.urls(for: .libraryDirectory, in: .userDomainMask).first?.appendingPathComponent("snippets_cache.json")
    
    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Image(systemName: "magnifyingglass")
                    .foregroundColor(.secondary)
                TextField("Search snippets...", text: $searchText)
                    .textFieldStyle(PlainTextFieldStyle())
                    .onChange(of: searchText) { _ in
                        filterSnippets()
                    }
            }
            .padding()
            .background(Color(.textBackgroundColor))
            
            Divider()
            
            if isLoading {
                ProgressView()
                    .padding()
            } else {
                List(filteredSnippets) { snippet in
                    VStack(alignment: .leading, spacing: 4) {
                        Text(snippet.title)
                            .font(.headline)
                        HStack {
                            ForEach(snippet.tags, id: \.self) { tag in
                                Text(tag)
                                    .font(.caption)
                                    .padding(2)
                                    .background(Color(.controlBackgroundColor))
                                    .cornerRadius(4)
                            }
                        }
                    }
                    .onTapGesture {
                        copyToClipboard(snippet.content)
                        selectedSnippet = snippet
                        copiedMessage = true
                        DispatchQueue.main.asyncAfter(deadline: .now() + 2) {
                            copiedMessage = false
                        }
                    }
                }
                .listStyle(.plain)
            }
            
            if copiedMessage, let snippet = selectedSnippet {
                Text("Copied: \(snippet.title)")
                    .font(.caption)
                    .foregroundColor(.green)
                    .padding(.bottom)
            }
        }
        .onAppear {
            loadSnippets()
        }
    }
    
    var filteredSnippets: [Snippet] {
        if searchText.isEmpty {
            return snippets
        }
        return snippets.filter {
            $0.title.lowercased().contains(searchText.lowercased()) ||
            $0.content.lowercased().contains(searchText.lowercased()) ||
            $0.tags.contains { $0.lowercased().contains(searchText.lowercased()) }
        }
    }
    
    func loadSnippets() {
        isLoading = true
        
        let url = URL(string: "\(serverURL)/api/snippets")!
        URLSession.shared.dataTask(with: url) { data, response, error in
            DispatchQueue.main.async {
                self.isLoading = false
                
                if let data = data {
                    do {
                        let decoded = try JSONDecoder().decode([Snippet].self, from: data)
                        self.snippets = decoded.filter { snippet in
                            let trimmedContent = snippet.content.trimmingCharacters(in: .whitespacesAndNewlines)
                            let validTags = snippet.tags.filter { validateTag($0) }
                            return !trimmedContent.isEmpty && !validTags.isEmpty
                        }.map { snippet in
                            Snippet(
                                id: snippet.id,
                                title: snippet.title,
                                content: snippet.content,
                                tags: snippet.tags.filter { validateTag($0) },
                                created_at: snippet.created_at
                            )
                        }
                        self.saveCache()
                    } catch {
                        print("Failed to decode: \(error)")
                        self.loadCache()
                    }
                } else {
                    print("Failed to fetch, loading cache")
                    self.loadCache()
                }
            }
        }.resume()
    }
    
    func loadCache() {
        guard let path = cachePath, FileManager.default.fileExists(atPath: path.path) else {
            return
        }
        
        do {
            let data = try Data(contentsOf: path)
            snippets = try JSONDecoder().decode([Snippet].self, from: data)
        } catch {
            print("Failed to load cache: \(error)")
        }
    }
    
    func saveCache() {
        guard let path = cachePath else { return }
        
        do {
            let data = try JSONEncoder().encode(snippets)
            try data.write(to: path)
        } catch {
            print("Failed to save cache: \(error)")
        }
    }
    
    func copyToClipboard(_ text: String) {
        let pasteboard = NSPasteboard.general
        pasteboard.clearContents()
        pasteboard.setString(text, forType: .string)
    }
}
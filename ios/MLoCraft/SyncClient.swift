import Foundation
import Security
import UIKit

struct SyncInfo: Decodable {
    let workspace_id: UUID
    let device_id: UUID
    let server_cursor: UInt64
    let pending_operations_count: Int
}

/// A change of this device that the server does not have yet.
struct SyncChange: Decodable, Identifiable, Equatable {
    let op_id: String
    let action: String
    let subject: String
    let title: String?

    var id: String { op_id }

    var subjectLabel: String {
        switch subject {
        case "task": String(localized: "Task")
        case "context": String(localized: "Context")
        case "flag": String(localized: "Flag")
        case "view": String(localized: "View")
        case "dashboard": String(localized: "Dashboard")
        case "automation": String(localized: "Automation")
        case "formatting_rule": String(localized: "Formatting rule")
        default: String(localized: "Other")
        }
    }

    var actionLabel: String {
        switch action {
        case "create": String(localized: "Added")
        case "delete": String(localized: "Deleted")
        default: String(localized: "Changed")
        }
    }
}

struct SyncDevice: Decodable, Identifiable {
    let device_id: UUID
    let device_name: String
    let last_seen_at: String
    let revoked: Bool
    var id: UUID { device_id }
}

enum SyncFailure: LocalizedError {
    case invalidURL
    case invalidResponse
    case server(String)

    var errorDescription: String? {
        switch self {
        case .invalidURL: "Use an HTTPS server URL. HTTP is allowed only for localhost."
        case .invalidResponse: "The sync server returned an invalid response."
        case .server(let message): message
        }
    }
}

enum SyncCredentials {
    private static let service = "org.mlocraft.ios.sync"
    private static let account = "device-token"
    private static let urlKey = "syncServerURL"

    static var serverURL: URL? {
        guard let value = UserDefaults.standard.string(forKey: urlKey) else { return nil }
        return URL(string: value)
    }

    static var token: String? {
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecReturnData as String: true,
            kSecMatchLimit as String: kSecMatchLimitOne
        ]
        var result: CFTypeRef?
        guard SecItemCopyMatching(query as CFDictionary, &result) == errSecSuccess,
              let data = result as? Data else { return nil }
        return String(data: data, encoding: .utf8)
    }

    static func save(url: URL, token: String) throws {
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account
        ]
        SecItemDelete(query as CFDictionary)
        var attributes = query
        attributes[kSecValueData as String] = Data(token.utf8)
        attributes[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        guard SecItemAdd(attributes as CFDictionary, nil) == errSecSuccess else {
            throw SyncFailure.server("Could not save the device token in Keychain.")
        }
        UserDefaults.standard.set(url.absoluteString, forKey: urlKey)
    }

    static func clear() {
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account
        ]
        SecItemDelete(query as CFDictionary)
        UserDefaults.standard.removeObject(forKey: urlKey)
    }
}

struct SyncTransport {
    let baseURL: URL
    let session: URLSession

    init(_ url: URL, session: URLSession = .shared) throws {
        guard let scheme = url.scheme?.lowercased(), let host = url.host,
              scheme == "https" || (scheme == "http" && ["localhost", "127.0.0.1"].contains(host)) else {
            throw SyncFailure.invalidURL
        }
        baseURL = url
        self.session = session
    }

    func request(_ path: String, method: String = "GET", token: String? = nil, body: Any? = nil) async throws -> Any {
        guard let url = URL(string: path, relativeTo: baseURL)?.absoluteURL else { throw SyncFailure.invalidURL }
        var request = URLRequest(url: url)
        request.httpMethod = method
        request.timeoutInterval = 30
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        if let token { request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization") }
        if let body {
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
            request.httpBody = try JSONSerialization.data(withJSONObject: body)
        }
        let (data, response) = try await session.data(for: request)
        guard let http = response as? HTTPURLResponse else { throw SyncFailure.invalidResponse }
        let object = try? JSONSerialization.jsonObject(with: data)
        guard (200..<300).contains(http.statusCode) else {
            let message = (object as? [String: Any])?["error"] as? String ?? "HTTP \(http.statusCode)"
            throw SyncFailure.server(message)
        }
        return object ?? [:]
    }
}

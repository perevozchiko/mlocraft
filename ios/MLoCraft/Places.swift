import CoreLocation
import MapKit
import SwiftUI

/// Finds where the device is, once each time it is asked.
@MainActor
final class LocationFinder: NSObject, ObservableObject, CLLocationManagerDelegate {
    enum State: Equatable {
        case idle, locating, denied
        case failed(String)
    }

    @Published private(set) var state = State.idle
    @Published private(set) var point: MapPoint?
    private let manager = CLLocationManager()

    override init() {
        super.init()
        manager.delegate = self
        manager.desiredAccuracy = kCLLocationAccuracyHundredMeters
    }

    func locate() {
        switch manager.authorizationStatus {
        case .notDetermined:
            state = .locating
            manager.requestWhenInUseAuthorization()
        case .denied, .restricted:
            state = .denied
        default:
            state = .locating
            manager.requestLocation()
        }
    }

    nonisolated func locationManagerDidChangeAuthorization(_ manager: CLLocationManager) {
        Task { @MainActor in
            // Only the answer to the question asked above.
            if self.state == .locating, self.manager.authorizationStatus != .notDetermined { self.locate() }
        }
    }

    nonisolated func locationManager(_ manager: CLLocationManager, didUpdateLocations locations: [CLLocation]) {
        guard let coordinate = locations.last?.coordinate else { return }
        let found = MapPoint(latitude: coordinate.latitude, longitude: coordinate.longitude)
        Task { @MainActor in
            self.point = found
            self.state = .idle
        }
    }

    nonisolated func locationManager(_ manager: CLLocationManager, didFailWithError error: Error) {
        let message = error.localizedDescription
        Task { @MainActor in self.state = .failed(message) }
    }
}

/// Keeps the list of nearby tasks up to date while it is shown.
struct NearbyList: ViewModifier {
    let isShown: Bool
    /// Whether something covers the list.
    let isCovered: Bool
    @ObservedObject var location: LocationFinder
    @Environment(\.scenePhase) private var scenePhase

    func body(content: Content) -> some View {
        content
            .overlay {
                if isShown, !isCovered, let message {
                    Text(message)
                        .font(.callout)
                        .foregroundStyle(.secondary)
                        .multilineTextAlignment(.center)
                        .padding(40)
                        .allowsHitTesting(false)
                        .accessibilityIdentifier("nearbyMessage")
                }
            }
            .onChange(of: isShown, initial: true) { _, isShown in
                if isShown { location.locate() }
            }
            .onChange(of: scenePhase) { _, phase in
                if phase == .active, isShown { location.locate() }
            }
    }

    private var message: String? {
        switch location.state {
        case .idle: nil
        case .locating: location.point == nil ? String(localized: "Finding your location…") : nil
        case .denied: String(localized: "MLoCraft has no access to your location. You can allow it in Settings.")
        case .failed(let message): location.point == nil ? message : nil
        }
    }
}

/// The contexts with their places.
struct PlacesView: View {
    @EnvironmentObject private var store: WorkspaceStore

    var body: some View {
        List {
            Section {
                if store.snapshot.contexts.isEmpty { Text("No contexts") }
                ForEach(store.snapshot.contexts) { context in
                    NavigationLink {
                        PlaceEditor(context: context)
                    } label: {
                        LabeledContent(context.name) {
                            if let place = context.place {
                                Text("\(place.radius) m")
                            } else {
                                Text("No place")
                            }
                        }
                    }
                }
            } footer: {
                Text("Nearby, in the menu, lists the actions whose context has a place where you are.")
            }
        }
        .navigationTitle("Places")
        .navigationBarTitleDisplayMode(.inline)
    }
}

private struct PlaceEditor: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    @StateObject private var location = LocationFinder()
    let context: ContextItem
    @State private var point: MapPoint?
    @State private var radius: Double
    @State private var camera: MapCameraPosition
    private static let radii = 50.0...2000.0

    init(context: ContextItem) {
        self.context = context
        let place = context.place
        _point = State(initialValue: place?.point)
        _radius = State(initialValue: place.map { Double($0.radius) } ?? 200)
        _camera = State(initialValue: place.map { Self.camera(at: $0.point, radius: Double($0.radius)) } ?? .automatic)
    }

    private static func camera(at point: MapPoint, radius: Double) -> MapCameraPosition {
        .region(MKCoordinateRegion(center: point.coordinate, latitudinalMeters: radius * 5, longitudinalMeters: radius * 5))
    }

    var body: some View {
        Form {
            Section {
                MapReader { proxy in
                    Map(position: $camera) {
                        if let point {
                            Marker(context.name, coordinate: point.coordinate)
                            MapCircle(center: point.coordinate, radius: radius)
                                .foregroundStyle(.blue.opacity(0.2))
                        }
                    }
                    .onTapGesture { position in
                        if let coordinate = proxy.convert(position, from: .local) {
                            point = MapPoint(latitude: coordinate.latitude, longitude: coordinate.longitude)
                        }
                    }
                }
                .frame(height: 320)
                .listRowInsets(EdgeInsets())
                Button("Use current location") { location.locate() }
                    .disabled(location.state == .locating)
            } footer: {
                switch location.state {
                case .denied: Text("MLoCraft has no access to your location. You can allow it in Settings.")
                case .failed(let message): Text(message)
                default: Text("Tap the map to choose the place.")
                }
            }
            if point != nil {
                Section {
                    LabeledContent("Radius", value: "\(Int(radius)) m")
                    // A larger radius may come from another device.
                    Slider(value: $radius, in: Self.radii.lowerBound...max(Self.radii.upperBound, Double(context.place?.radius ?? 0)), step: 50)
                        .accessibilityLabel("Radius")
                    Button("Remove place", role: .destructive) { point = nil }
                }
            }
        }
        .onChange(of: location.point) { _, found in
            guard let found else { return }
            point = found
            camera = Self.camera(at: found, radius: radius)
        }
        .navigationTitle(context.name)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .confirmationAction) {
                Button("Save") {
                    let place = point.map { ContextPlace(point: $0, radius: UInt32(radius)) }
                    if store.setPlace(place, ofContext: context.id) { dismiss() }
                }
            }
        }
    }
}

extension MapPoint {
    var coordinate: CLLocationCoordinate2D { CLLocationCoordinate2D(latitude: latitude, longitude: longitude) }
}
